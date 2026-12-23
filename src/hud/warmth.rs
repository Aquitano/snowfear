//! The warmth gauge: a round instrument with a needle. It hides aboard while all is well.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{palette::*, raster::Ramp, raster::tone},
    cold::{Air, Exposure, Stage},
    player::Player,
    run::{Run, Screen},
    strangers::Stranger,
};

/// Around the gauge of a player.
#[derive(Component)]
pub struct WarmthPanel(pub usize);

#[derive(Component)]
pub struct Dial(pub usize);

pub const DIAL_SIZE: u32 = 43;
const MARKS: [f32; 3] = [15.0, 35.0, 60.0];
/// A loss of this much at once is a bite, not the weather.
const BITE: f32 = 3.0;
const BITE_SHOWS: f32 = 0.5;
const STAYS_WHEN_WELL: f32 = 1.5;
const STAYS_AFTER_A_LOSS: f32 = 4.0;

#[derive(Default, Clone, Copy, PartialEq)]
struct Reading {
    level: i32,
    limit: i32,
    /// Where the level was before the last bite.
    lost_from: i32,
    /// Chevrons, below zero for falling.
    trend: i32,
    alarm: bool,
}

#[derive(Default)]
pub struct Watch {
    warmth: f32,
    limit: f32,
    lost_from: f32,
    bitten: f32,
    stays: f32,
    drawn: Option<Reading>,
}

pub fn show_warmth(
    time: Res<Time>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    players: Query<(&Player, &Exposure)>,
    strangers: Query<&Stranger>,
    mut images: ResMut<Assets<Image>>,
    mut dials: Query<(&Dial, &ImageNode, &mut UiTransform)>,
    mut panels: Query<(&WarmthPanel, &mut Node)>,
    mut watches: Local<[Watch; 2]>,
) {
    let dt = time.delta_secs();
    let in_danger = strangers.iter().any(|stranger| stranger.aboard);
    for (player, exposure) in &players {
        let who = player.who;
        let warmth = run.crew[who].warmth;
        let watch = &mut watches[who];
        let limit = run.max_warmth(who);
        if *screen.get() != Screen::Playing {
            *watch = Watch {
                warmth,
                limit,
                ..default()
            };
            continue;
        }
        let change = warmth - watch.warmth;
        if change < -BITE {
            watch.lost_from = watch.warmth;
            watch.bitten = BITE_SHOWS;
        }
        watch.bitten = (watch.bitten - dt).max(0.0);
        if watch.bitten == 0.0 {
            watch.lost_from = (watch.lost_from - 60.0 * dt).max(warmth);
        }

        let outside = !player.aboard;
        watch.stays = (watch.stays - dt).max(0.0);
        if outside || in_danger || change < 0.0 || warmth < limit - 0.1 {
            watch.stays = watch.stays.max(STAYS_WHEN_WELL);
        }
        if limit < watch.limit || outside && limit < 100.0 {
            watch.stays = STAYS_AFTER_A_LOSS;
        }
        watch.limit = limit;
        let display = if watch.stays > 0.0 {
            Display::Flex
        } else {
            Display::None
        };
        for (_, mut panel) in panels.iter_mut().filter(|(panel, _)| panel.0 == who) {
            if panel.display != display {
                panel.display = display;
            }
        }

        let shake = if watch.bitten > 0.0 {
            let swing = (watch.bitten * 70.0).sin() * watch.bitten * 6.0;
            Val2::px(swing.round(), 0.0)
        } else {
            Val2::ZERO
        };
        let mut picture = None;
        for (_, image, mut transform) in dials.iter_mut().filter(|(dial, ..)| dial.0 == who) {
            picture = Some(image.image.id());
            if transform.translation != shake {
                transform.translation = shake;
            }
        }

        let speed = match exposure.per_second.abs() {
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
        let numb = Stage::of(warmth) == Stage::Numb;
        let reading = Reading {
            level: warmth.ceil() as i32,
            limit: limit.round() as i32,
            lost_from: watch.lost_from.ceil() as i32,
            trend: if dt == 0.0 {
                watch.drawn.map_or(0, |drawn| drawn.trend)
            } else {
                trend
            },
            alarm: numb && (time.elapsed_secs() * 3.0) as i32 % 2 == 0,
        };
        watch.warmth = warmth;
        if let Some(picture) = picture
            && watch.stays > 0.0
            && watch.drawn != Some(reading)
        {
            watch.drawn = Some(reading);
            let _ = images.insert(picture, reading.draw());
        }
    }
}

pub fn air_word(air: Air) -> &'static str {
    match air {
        Air::Aboard => "On the train",
        Air::ByAFire => "By the fire",
        Air::Sheltered => "Out of the wind",
        Air::Open => "Open wind",
        Air::Storm => "Storm",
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
                return (tone(&BRASS, 1.9 + light * 1.5), 255);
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
        let ramp: &Ramp = match Stage::of(self.level as f32) {
            Stage::Warm => &EMBER,
            Stage::Chilled => &OCHRE,
            Stage::Freezing => &COLD_LIGHT,
            Stage::Numb => &FLARE,
        };
        match level {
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
