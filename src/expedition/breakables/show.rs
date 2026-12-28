//! Firelight, arcing current and the signs of a live trap. Particles
//! only describe the effect. All contacts use the test in Released.
use super::*;
use crate::{
    InRun,
    effects::{Cloud, Particle, speck},
};
use Reaction::*;

// A broken line, brightest at the centre, joining the coil to each
// target. Use actual hit positions, even at the edge of the discharge.
pub(super) fn arc(commands: &mut Commands, art: &Art, from: Vec2, to: Vec2) {
    let v = to - from;
    let across = v.normalize_or_zero().perp();
    let steps = (v.length() * 11.).ceil().max(4.) as u32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let kink = (t * 16.).sin() * (std::f32::consts::PI * t).sin();
        let tile = from + v * t + across * (0.23 * kink);
        let height = 8. + 7. * t + (t * 22.).sin() * 2.;
        let bright = i % 3 != 0;
        let color = if bright {
            Color::srgb(0.82, 1., 1.)
        } else {
            Color::srgb(0.2, 0.87, 1.)
        };
        commands.spawn((
            speck(art, color, if bright { 2.6 } else { 4. }),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.,
                gravity: 0.,
                left: 0.11 + 0.04 * kink,
            },
            Pos::at(tile, height),
            Layer::NearSide,
            Nudge(0.52),
        ));
    }
}

impl Released {
    pub(super) fn light(&self) -> Glow {
        let t = self.ticks as f32 * SECONDS;
        let left = (self.what.duration() - self.ticks) as f32 * SECONDS;
        let pulse = (t * 8.).sin();
        let (radius, power, height) = match self.what {
            Warm => (118., 1.72 + 0.19 * pulse, 9.),
            Lure => (111., 1.37 + 0.25 * pulse, 12.),
            Snare => (98., 1.22 + 0.16 * pulse, 4.),
            Roll => (64., 1.02, 6.),
            Pull => (132., 1.5 + 0.52 * pulse, 0.),
            Burst => (74., 1.45 + 0.75 * (t * t * 10.).sin(), 12.),
            Arc => (
                132.,
                0.62 + 1.9 * (1. - (self.ticks % 40) as f32 / 18.).max(0.),
                9.,
            ),
            Blow | Freeze => (129., 1.8, 8.),
        };
        let fade = match self.what {
            Warm | Snare | Lure | Freeze | Blow => (left * 2.5).min(1.),
            _ => 1.,
        };
        Glow::new(self.what.colour(self.stop), radius, power * fade).halo(16., 0.38 * fade, height)
    }

    pub(super) fn show(
        &self,
        commands: &mut Commands,
        art: &Art,
        ground: &Ground,
        cues: &mut MessageWriter<By>,
        pos: &mut Pos,
    ) {
        let colour = hint(self.stop).1;
        let rgb = self.what.colour(self.stop);
        let tick = self.ticks;
        let t = tick as f32 * SECONDS;
        let around = Vec2::from_angle(tick as f32 * 2.4);
        let layer = Layer::NearSide;
        if tick == 0 {
            let sound = match self.what {
                Warm => Cue::FireFlares,
                Blow => Cue::BoilerVents,
                Roll => Cue::FrameRattles,
                Burst | Lure => Cue::FlareLit,
                Snare => Cue::ValveOpens,
                Arc | Pull => Cue::LampsCatch,
                Freeze => Cue::IceBreaks,
            };
            cues.write(by(sound));
        }
        let spark = |commands: &mut Commands, at: Pos, drift: Vec2, rise: f32, left: f32| {
            commands.spawn((
                speck(art, colour, 2.4),
                Particle {
                    drift,
                    rise,
                    gravity: 0.,
                    left,
                },
                at,
                layer,
                Nudge(0.42),
            ));
        };
        match self.what {
            Burst if tick == FUSE => {
                let ice = self.stop == Stop::DrillCamp;
                cues.write(by(if ice {
                    Cue::IceBreaks
                } else {
                    Cue::BoilerBursts
                }));
                flash(commands, *pos, rgb, 185., 3.7, 0.46);
                spray(commands, art, *pos, layer, colour, 16);
                ring(commands, art, *pos, layer, colour, self.what.radius());
            }
            Burst if tick.is_multiple_of(3) => {
                spark(
                    commands,
                    Pos::at(pos.tile + Vec2::splat(0.18), 12.),
                    around * 1.27,
                    29.,
                    0.22,
                );
            }
            Pull => {
                pos.height = (t * 73.).min(21.);
                if tick == HOLD {
                    cues.write(by(Cue::BoilerVents));
                    flash(commands, *pos, rgb, 160., 3.3, 0.43);
                    ring(commands, art, Pos::at(pos.tile, 2.), layer, colour, 5.);
                } else if tick.is_multiple_of(3) {
                    let ray = Vec2::from_angle(t * 9.);
                    for offset in [ray, -ray, ray.perp(), -ray.perp()] {
                        let point = pos.tile + offset * 3.1;
                        if ground.is_clear(pos.tile, point) {
                            spark(commands, Pos::at(point, 1.), -offset * 6.6, 42., 0.47);
                        }
                    }
                }
            }
            Blow if tick == 0 => {
                for i in 0..11 {
                    let sweep = (i as f32 - 5.) * 0.128;
                    let ray = self.along.rotate(Vec2::from_angle(sweep));
                    let to = ray * 5.7;
                    // Keep the steam on this side of a wall.
                    let end = pos.tile + to;
                    let travel = ground.wall_between(pos.tile, end).unwrap_or(end);
                    let left = pos.tile.distance(travel) * 0.1;
                    if left > 0.04 {
                        puff(commands, art, *pos, colour, i, ray * 10., left);
                    }
                }
            }
            Arc if self.pulses() => {
                flash(commands, *pos, rgb, 140., 1.8, 0.23);
            }
            Freeze if tick == 0 => {
                spray(commands, art, *pos, layer, colour, 13);
            }
            Snare => {
                if tick.is_multiple_of(4) {
                    let edge = pos.tile + around * 2.56;
                    if ground.is_clear(pos.tile, edge) {
                        if self.stop == Stop::Ward {
                            puff(
                                commands,
                                art,
                                Pos::at(edge, 1.),
                                colour,
                                tick,
                                -around * 2.,
                                1.16,
                            );
                        } else {
                            spark(commands, Pos::at(edge, 2.), -around * 0.38, 4., 1.);
                        }
                    }
                }
            }
            Warm if tick.is_multiple_of(6) => {
                let flower = self.stop == Stop::Glasshouse;
                let at = pos.tile + around * if flower { 1.15 } else { 0.24 };
                spark(
                    commands,
                    Pos::at(at, 6.),
                    around * 0.32,
                    if flower { 18. } else { 29. },
                    0.84,
                );
            }
            Lure => {
                if self.stop == Stop::Express {
                    pos.height = (t * 43.).min(29.) + 3. * (t * 4.).sin();
                }
                if tick.is_multiple_of(6) {
                    spark(
                        commands,
                        Pos::at(pos.tile, pos.height + 11.),
                        around * 0.88,
                        21.,
                        0.68,
                    );
                }
            }
            Roll if tick.is_multiple_of(3) => {
                spark(
                    commands,
                    Pos::at(pos.tile + around * 0.4, 1.),
                    -self.along * 1.25,
                    8.,
                    0.23,
                );
            }
            _ => {}
        }
    }
}

fn puff(
    commands: &mut Commands,
    art: &Art,
    at: Pos,
    colour: Color,
    index: u32,
    drift: Vec2,
    seconds: f32,
) {
    let (mut sprite, anchor) = art.sprite(Look::Puff((index % 3) as u8));
    sprite.color = colour;
    commands.spawn((
        InRun,
        sprite,
        anchor,
        at,
        Layer::NearSide,
        Nudge(0.26),
        Particle {
            drift,
            rise: 19.,
            gravity: 0.,
            left: seconds,
        },
        Cloud {
            seconds,
            from: Vec2::new(8., 5.),
            to: Vec2::new(36., 23.),
            alpha: 0.46,
        },
    ));
}
