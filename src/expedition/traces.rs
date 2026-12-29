//! A short line of prints leading back through the drifts. Only the picture
//! uses them. In particular no trail can change a creature's line of sight.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    effects::Vanishes,
    iso::{Layer, Nudge, Pos},
    player::Player,
    run::{Journey, Run, SEATS},
    stops::{self, AtStop},
};

const STRIDE: f32 = 0.62;
const WIDTH: f32 = 0.21;
const OPACITY: f32 = 0.64;

#[derive(Default, Clone, Copy)]
pub struct Pace {
    previous: Option<Vec2>,
    right: bool,
}

impl Pace {
    fn step(&mut self, here: Vec2) -> Option<(Vec2, u8)> {
        let Some(last) = self.previous else {
            self.previous = Some(here);
            return None;
        };
        let delta = here - last;
        if delta.length_squared() < STRIDE * STRIDE {
            return None;
        }
        // A recall, a jump between test stops or a crew member reappearing
        // should not leave a print in the middle of a wall.
        if delta.length_squared() > 2.25 {
            self.previous = Some(here);
            return None;
        }
        let along = delta.normalize();
        let tile = last + along.perp() * if self.right { WIDTH } else { -WIDTH };
        self.right = !self.right;
        self.previous = Some(last + along * STRIDE);
        let turn = along.to_angle() / std::f32::consts::FRAC_PI_4;
        Some((tile, (turn.round() as i32).rem_euclid(8) as u8))
    }
}

pub fn walk(
    mut commands: Commands,
    run: Res<Run>,
    art: Res<Art>,
    players: Query<(&Player, &Pos)>,
    mut steps: Local<[Pace; SEATS]>,
) {
    let Journey::Docked(stop) = run.journey else {
        *steps = Default::default();
        return;
    };
    for (player, at) in &players {
        let pace = &mut steps[player.who];
        if player.aboard
            || player.is_dashing()
            || player.leap.is_some()
            || player.tram.is_some()
            || at.height > 1.
            || run.person(player.who).is_none_or(|p| p.fallen.is_some())
        {
            pace.previous = None;
            continue;
        }
        let Some((tile, direction)) = pace.step(at.tile) else {
            continue;
        };
        if !stops::takes_prints(stop, tile) {
            continue;
        }
        let (mut sprite, anchor) = art.sprite(Look::Bootprint(direction));
        sprite.color.set_alpha(OPACITY);
        commands.spawn((
            sprite,
            anchor,
            crate::InRun,
            AtStop,
            Pos::at(tile, 0.2),
            Layer::Ground,
            Nudge(31.5),
            Vanishes::after(7.5).from(OPACITY),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stops::{Stop, districts};

    #[test]
    fn short_steps_do_not_slide_and_a_warp_leaves_no_tracks() {
        let mut pace = Pace::default();
        assert_eq!(pace.step(Vec2::ZERO), None);
        assert_eq!(pace.step(Vec2::X * 0.3), None);
        assert_eq!(pace.step(Vec2::X * 0.7), Some((-Vec2::Y * WIDTH, 0)));
        assert_eq!(
            pace.step(Vec2::X * 1.3),
            Some((Vec2::new(STRIDE, WIDTH), 0))
        );
        assert_eq!(pace.step(Vec2::splat(22.)), None);
        assert_eq!(pace.step(Vec2::new(22., 21.)).unwrap().1, 6);
    }

    #[test]
    fn tracks_cross_the_service_road_but_spare_signals_and_working_tiles() {
        for stop in Stop::ALL {
            assert!(!stops::takes_prints(stop, Vec2::new(4.5, 7.5)));
            if let Some(at) = districts::point(stop, b'!') {
                assert!(!stops::takes_prints(stop, at));
            }
            if districts::square(stop).is_some() {
                let road = Vec2::new(14.5, districts::LINE as f32 - 4.5);
                assert!(stops::takes_prints(stop, road));
                if let Some(at) = districts::point(stop, b':') {
                    assert!(!stops::takes_prints(stop, at));
                }
            }
        }
        assert!(stops::takes_prints(Stop::Village, Vec2::new(6.5, 23.5)));
    }
}
