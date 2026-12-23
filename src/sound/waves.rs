//! How each sound is made.

use std::f32::consts::TAU;

use super::{
    Cue,
    synth::{
        Filter, Noise, RATE, Wave, add, blow, creak, echo, finish, grit, hiss, layer, muffle,
        pluck, render, seamless, strike, swell, wander,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sound {
    Bed(Bed),
    Cue(Cue),
    Joint(Room),
    Halt,
    Depart,
    TunnelMouth,
    Creak(u8),
    Pipe,
    Ember(u8),
    SnowStep(u8),
    FloorStep(u8),
    Heartbeat,
    Shiver,
    FarIce,
    Rummage,
    Strain,
    StrangerStep,
    StrangerNotices,
    StrangerReaches,
}

/// What sounds all the time and only gets louder or quieter.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Bed {
    Rumble,
    Wheels,
    Tunnel,
    Brakes,
    Steam,
    Fire,
    Flare,
    Wind,
    /// Heard on the other side, so the wind is as wide as the land.
    FarWind,
    MuffledWind,
    Howl,
    Rasp,
}

/// Where a rail joint is heard from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Room {
    Car,
    Open,
    Tunnel,
}

impl Sound {
    /// Everything the world needs without warning. Cues are short enough to be made on first use.
    pub fn of_the_world() -> impl Iterator<Item = Sound> {
        let beds = [
            Bed::Wind,
            Bed::FarWind,
            Bed::Rumble,
            Bed::Wheels,
            Bed::Fire,
            Bed::MuffledWind,
            Bed::Brakes,
            Bed::Tunnel,
            Bed::Steam,
            Bed::Howl,
            Bed::Rasp,
            Bed::Flare,
        ];
        let rooms = [Room::Open, Room::Car, Room::Tunnel];
        rooms
            .map(Sound::Joint)
            .into_iter()
            .chain(beds.map(Sound::Bed))
            .chain((0..4).flat_map(|n| [Sound::SnowStep(n), Sound::FloorStep(n), Sound::Ember(n)]))
            .chain((0..3).map(Sound::Creak))
            .chain([
                Sound::Halt,
                Sound::Depart,
                Sound::TunnelMouth,
                Sound::Pipe,
                Sound::Heartbeat,
                Sound::Shiver,
                Sound::FarIce,
                Sound::Rummage,
                Sound::Strain,
                Sound::StrangerStep,
                Sound::StrangerNotices,
                Sound::StrangerReaches,
            ])
    }

    pub fn make(self) -> Wave {
        match self {
            Sound::Bed(bed) => finish(bed.make(), true),
            Sound::Cue(cue) => finish(cue.make(), false),
            _ => finish(self.make_once(), false),
        }
    }

    fn make_once(self) -> Wave {
        match self {
            Sound::Bed(_) | Sound::Cue(_) => unreachable!("made elsewhere"),
            Sound::Joint(room) => joint(room),
            Sound::Halt => layer([
                (0.0, 0.6, thud(58.0, 0.12)),
                (0.05, 0.35, muffle(coupler(1.0), 1400.0)),
                (0.31, 0.22, muffle(coupler(0.93), 1200.0)),
                (0.62, 0.12, muffle(coupler(0.88), 900.0)),
                (0.25, 0.3, sigh(2.4)),
            ]),
            Sound::Depart => layer([
                (0.0, 0.25, muffle(coupler(0.9), 1000.0)),
                (0.24, 0.4, muffle(coupler(0.96), 1300.0)),
                (0.45, 0.6, muffle(coupler(1.0), 1500.0)),
                (0.48, 0.6, thud(52.0, 0.16)),
                (0.6, 0.35, creak(5, 0.9, &WOOD, |t| 34.0 + 30.0 * t)),
            ]),
            Sound::TunnelMouth => layer([
                (0.0, 1.0, thud(41.0, 0.22)),
                (0.0, 0.5, hiss(21, 0.9, 190.0, 0.8, |t| pluck(t, 0.05, 0.2))),
            ]),
            Sound::Creak(n) => {
                let slow = 26.0 + 9.0 * n as f32;
                let bend = [22.0, -14.0, 40.0][n as usize % 3];
                let seconds = 0.6 + 0.2 * n as f32;
                let wood = creak(60 + n as u64, seconds, &WOOD, |t| slow + bend * t / seconds);
                muffle(wood, 1500.0)
            }
            Sound::Pipe => layer([(0.0, 0.7, pipe()), (0.19, 1.0, pipe()), (0.55, 0.3, pipe())]),
            Sound::Ember(n) => {
                let hz = [1900.0, 2600.0, 1300.0, 3400.0][n as usize % 4];
                layer([
                    (
                        0.0,
                        1.0,
                        grit(80 + n as u64, 0.09, 0.002, (hz, 0.8), |t| {
                            500.0 * pluck(t, 0.001, 0.02)
                        }),
                    ),
                    (0.0, 0.3, strike(&[(hz * 0.21, 0.012, 1.0)])),
                ])
            }
            Sound::SnowStep(n) => {
                let seed = 100 + n as u64 * 3;
                let pitch = 1.0 + 0.09 * n as f32;
                layer([
                    (
                        0.0,
                        1.0,
                        grit(seed, 0.2, 0.0022, (1250.0 * pitch, 0.55), |t| {
                            2600.0 * pluck(t, 0.035, 0.045)
                        }),
                    ),
                    (
                        0.05,
                        0.4,
                        grit(seed + 1, 0.16, 0.0012, (3300.0 * pitch, 0.9), |t| {
                            1500.0 * swell(t, 0.13)
                        }),
                    ),
                    (
                        0.0,
                        0.5,
                        hiss(seed + 2, 0.16, 150.0, 0.9, |t| pluck(t, 0.012, 0.03)),
                    ),
                ])
            }
            Sound::FloorStep(n) => {
                let pitch = [1.0, 1.08, 0.94, 1.15][n as usize % 4];
                let seed = 130 + n as u64;
                let board = strike(&[
                    (104.0 * pitch, 0.026, 1.0),
                    (223.0 * pitch, 0.02, 0.8),
                    (391.0 * pitch, 0.012, 0.5),
                ]);
                layer([
                    (0.0, 1.0, board),
                    (
                        0.0,
                        0.35,
                        hiss(seed, 0.08, 620.0, 0.7, |t| pluck(t, 0.002, 0.01)),
                    ),
                    (
                        0.045,
                        0.1,
                        hiss(seed + 10, 0.08, 1300.0, 0.7, |t| swell(t, 0.07)),
                    ),
                ])
            }
            Sound::Heartbeat => {
                let beat = |hz: f32| {
                    strike(&[
                        (hz, 0.05, 1.0),
                        (hz * 2.02, 0.04, 0.8),
                        (hz * 3.1, 0.028, 0.5),
                        (hz * 4.3, 0.015, 0.25),
                    ])
                };
                layer([(0.0, 1.0, beat(54.0)), (0.29, 0.6, beat(62.0))])
            }
            Sound::Shiver => shiver(),
            Sound::FarIce => far_ice(),
            Sound::Rummage => layer([
                (
                    0.0,
                    0.8,
                    grit(170, 0.3, 0.003, (1500.0, 0.7), |t| {
                        700.0 * wander(t, 0.17, 1.0)
                    }),
                ),
                (
                    0.04,
                    0.35,
                    strike(&[(1430.0, 0.03, 1.0), (2210.0, 0.02, 0.5)]),
                ),
                (
                    0.17,
                    0.6,
                    strike(&[(240.0, 0.025, 1.0), (410.0, 0.02, 0.5)]),
                ),
            ]),
            Sound::Strain => creak(
                180,
                0.42,
                &[(520.0, 9.0), (1370.0, 14.0), (2280.0, 18.0)],
                |t| 55.0 + 90.0 * t,
            ),
            Sound::StrangerStep => layer([
                (
                    0.0,
                    1.0,
                    grit(190, 0.34, 0.004, (620.0, 0.6), |t| 1500.0 * swell(t, 0.32)),
                ),
                (0.06, 0.8, thud(66.0, 0.05)),
            ]),
            Sound::StrangerNotices => rattle_of_ice(0.75, |t| 46.0 - 26.0 * t, 620.0),
            Sound::StrangerReaches => layer([
                (
                    0.0,
                    0.7,
                    hiss(201, 0.42, 1250.0, 1.6, |t| (t / 0.4).powi(2).min(1.0)),
                ),
                (0.0, 0.8, rattle_of_ice(0.42, |t| 34.0 + 90.0 * t, 760.0)),
            ]),
        }
    }
}

const WOOD: [(f32, f32); 4] = [(310.0, 7.0), (540.0, 9.0), (870.0, 11.0), (1290.0, 12.0)];

impl Bed {
    fn make(self) -> Wave {
        match self {
            Bed::Rumble => {
                let (mut floor, mut body) = (Filter::new(64.0, 0.8), Filter::new(185.0, 1.0));
                let wave = blow(
                    1,
                    10.5,
                    |t| [0.7 + 0.5 * wander(t, 2.3, 1.0), wander(t, 3.1, 2.0)],
                    |white, [push, hum]| {
                        floor.low(white) * 1.5 * push + body.band(white) * 0.8 * hum
                    },
                );
                seamless(wave, 1.5)
            }
            Bed::Wheels => {
                let (mut roll, mut ring) = (Filter::new(420.0, 0.7), Filter::new(1130.0, 6.0));
                let wave = blow(
                    2,
                    8.2,
                    |t| [0.6 + 0.6 * wander(t, 0.61, 3.0), 0.25 * wander(t, 1.9, 5.0)],
                    |white, [rolls, rings]| roll.band(white) * rolls + ring.band(white) * rings,
                );
                seamless(wave, 1.2)
            }
            Bed::Tunnel => {
                let mut walls = [(112.0, 5.0), (187.0, 6.0), (298.0, 6.0), (465.0, 5.0)]
                    .map(|(hz, q)| Filter::new(hz, q));
                let mut air = Filter::new(700.0, 0.6);
                let wave = blow(
                    3,
                    6.5,
                    |t| [0.7 + 0.5 * wander(t, 1.3, 2.0)],
                    |white, [swells]| {
                        let boom: f32 = walls.iter_mut().map(|wall| wall.band(white)).sum();
                        boom * swells + air.band(white) * 0.16
                    },
                );
                seamless(wave, 1.5)
            }
            Bed::Brakes => {
                let mut squeal = [(890.0, 34.0), (1335.0, 40.0), (2140.0, 46.0)]
                    .map(|(hz, q)| Filter::new(hz, q));
                let mut grind = Filter::new(330.0, 0.8);
                let wave = blow(
                    4,
                    5.0,
                    |t| [0.8 * wander(t, 0.9, 1.0), 0.4 + 0.4 * wander(t, 0.13, 4.0)],
                    |white, [sings, grinds]| {
                        let sing: f32 = squeal.iter_mut().map(|edge| edge.band(white)).sum();
                        sing * sings + grind.band(white) * grinds
                    },
                );
                seamless(wave, 1.0)
            }
            Bed::Steam => {
                let (mut leak, mut chest) = (Filter::new(2300.0, 0.6), Filter::new(170.0, 1.0));
                let pump = |t: f32| {
                    let stroke = (t % 1.6) / 1.6;
                    [pluck(stroke, 0.12, 0.16) + 0.4 * pluck((stroke + 0.45) % 1.0, 0.1, 0.1)]
                };
                let wave = blow(5, 12.8, pump, |white, [pump]| {
                    leak.band(white) * (0.1 + 0.32 * pump) + chest.band(white) * (0.5 + 1.6 * pump)
                });
                // The overlap is one stroke, so the pump keeps time over the seam.
                seamless(wave, 1.6)
            }
            Bed::Fire => {
                let (mut body, mut flame) = (Filter::new(120.0, 0.8), Filter::new(430.0, 0.6));
                let wave = blow(
                    6,
                    9.0,
                    |t| [wander(t, 0.23, 1.0) * wander(t, 1.7, 2.0)],
                    |white, [flutter]| {
                        body.low(white) * (0.8 + flutter) + flame.band(white) * 0.5 * flutter
                    },
                );
                let ticks = grit(61, 9.0, 0.0011, (2700.0, 0.8), |t| {
                    26.0 * wander(t, 0.8, 3.0)
                });
                seamless(layer([(0.0, 1.0, wave), (0.0, 0.7, ticks)]), 1.2)
            }
            Bed::Flare => {
                let (mut jet, mut roar) = (Filter::new(3600.0, 0.8), Filter::new(520.0, 0.8));
                let burn = |t: f32| {
                    [
                        0.55 + 0.45 * wander(t, 0.09, 1.0) * wander(t, 0.7, 2.0),
                        0.6 * wander(t, 0.31, 3.0),
                    ]
                };
                let wave = blow(7, 4.6, burn, |white, [spits, roars]| {
                    jet.band(white) * spits + roar.band(white) * roars
                });
                seamless(wave, 0.6)
            }
            Bed::Wind => {
                let wave = gusts(8, 16.0, |t| 260.0 + 420.0 * wander(t, 7.3, 1.0), 0.8, 7.3);
                seamless(wave, 2.0)
            }
            Bed::FarWind => {
                let wave = gusts(14, 13.0, |t| 210.0 + 330.0 * wander(t, 5.9, 4.0), 0.9, 5.9);
                seamless(wave, 2.0)
            }
            Bed::MuffledWind => {
                let wave = gusts(9, 12.0, |t| 130.0 + 120.0 * wander(t, 5.1, 2.0), 1.1, 5.1);
                seamless(muffle(wave, 420.0), 2.0)
            }
            Bed::Howl => {
                let howl = |seed, base: f32, phase| {
                    gusts(
                        seed,
                        13.0,
                        move |t| base * (0.8 + 0.5 * wander(t, 4.7, phase)),
                        9.0,
                        4.7,
                    )
                };
                let spray = grit(12, 13.0, 0.0018, (4200.0, 0.7), |t| {
                    900.0 * wander(t, 2.9, 3.0)
                });
                let wave = layer([
                    (0.0, 1.0, howl(10, 520.0, 1.0)),
                    (0.0, 0.6, howl(11, 810.0, 4.0)),
                    (0.0, 0.5, spray),
                ]);
                seamless(wave, 1.5)
            }
            Bed::Rasp => {
                // Two breaths in one round, in through frost and out again.
                let breath = |t: f32| {
                    let at = (t % 1.45) / 1.45;
                    [
                        swell(at, 0.42) + 0.7 * swell(at - 0.5, 0.45),
                        37.0 + 9.0 * wander(t, 0.7, 1.0),
                    ]
                };
                let (mut throat, mut frost) = (Filter::new(540.0, 2.2), Filter::new(1650.0, 2.6));
                let mut phase = 0.0;
                let wave = blow(13, 4.35, breath, |white, [breath, clicks]| {
                    phase = (phase + clicks / RATE as f32) % 1.0;
                    let push = white * breath * (0.25 + 0.75 * (-phase * 5.0).exp());
                    throat.band(push) + 0.45 * frost.band(push)
                });
                seamless(wave, 1.45)
            }
        }
    }
}

/// Wind whose pitch and strength wander.
fn gusts(seed: u64, seconds: f32, hz: impl Fn(f32) -> f32, q: f32, period: f32) -> Wave {
    let mut filter = Filter::default();
    let mut deep = Filter::new(hz(0.0) * 0.4, 0.7);
    let mut air = Filter::new(1100.0, 0.6);
    let mut tuned = 0.0;
    let now = |t| [hz(t), 0.35 + wander(t, period * 0.71, 5.0)];
    blow(seed, seconds, now, |white, [hz, strength]| {
        if hz != tuned {
            filter.tune(hz, q);
            tuned = hz;
        }
        air.low(filter.band(white) + 0.5 * deep.low(white)) * strength
    })
}

fn thud(hz: f32, decay: f32) -> Wave {
    render(decay * 6.0, |t| {
        // A little higher at first, as if something gives.
        let sweep = hz * (t + 0.02 * (1.0 - (-t / 0.02).exp()));
        let body = (TAU * sweep).sin() + 0.4 * (TAU * sweep * 2.03).sin() * (-t / decay).exp();
        // Driven a little, so that small speakers have something to play.
        (body * 1.8).tanh() * pluck(t, 0.003, decay)
    })
}

fn coupler(pitch: f32) -> Wave {
    layer([
        (
            0.0,
            1.0,
            strike(&[
                (233.0 * pitch, 0.06, 1.0),
                (512.0 * pitch, 0.08, 0.6),
                (947.0 * pitch, 0.05, 0.45),
                (1690.0 * pitch, 0.03, 0.3),
            ]),
        ),
        (
            0.0,
            0.5,
            hiss(30, 0.08, 1100.0, 0.7, |t| pluck(t, 0.001, 0.012)),
        ),
    ])
}

fn pipe() -> Wave {
    muffle(
        strike(&[
            (212.0, 0.05, 1.0),
            (587.0, 0.07, 0.5),
            (1040.0, 0.035, 0.25),
        ]),
        1300.0,
    )
}

fn sigh(seconds: f32) -> Wave {
    let (mut noise, mut filter) = (Noise::new(40), Filter::new(1900.0, 0.7));
    let mut count = 0;
    render(seconds, |t| {
        if count % 64 == 0 {
            filter.tune(500.0 + 1500.0 * (-t / (seconds * 0.4)).exp(), 0.7);
        }
        count += 1;
        filter.band(noise.next()) * pluck(t, 0.12, seconds * 0.28)
    })
}

fn joint(room: Room) -> Wave {
    let steel = |ring: f32| {
        strike(&[
            (196.0, 0.05, 1.0),
            (347.0, 0.06 * ring, 0.6),
            (611.0, 0.07 * ring, 0.4),
            (1180.0, 0.06 * ring, 0.3),
        ])
    };
    let blow = hiss(41, 0.12, 420.0, 0.7, |t| pluck(t, 0.001, 0.018));
    let heavy = thud(57.0, 0.085);
    match room {
        Room::Car => {
            let hit = layer([
                (0.0, 1.0, heavy),
                (0.004, 0.75, steel(0.7)),
                (0.0, 0.5, blow),
            ]);
            // The floor of the car answers a moment later.
            let floor = strike(&[(83.0, 0.06, 0.8), (118.0, 0.05, 1.0), (241.0, 0.035, 0.6)]);
            let car = layer([(0.0, 1.0, muffle(hit, 850.0)), (0.034, 0.3, floor)]);
            echo(car, 0.25, 600.0, 0.12)
        }
        Room::Open => layer([
            (0.0, 0.9, heavy),
            (0.003, 0.7, steel(1.3)),
            (0.0, 0.5, blow),
        ]),
        Room::Tunnel => {
            let hit = layer([
                (0.0, 1.0, heavy),
                (0.003, 0.6, steel(1.2)),
                (0.0, 0.45, blow),
            ]);
            echo(muffle(hit, 1500.0), 1.5, 1400.0, 0.5)
        }
    }
}

fn shiver() -> Wave {
    let mut noise = Noise::new(50);
    let mut mouth = [(620.0, 2.0), (1480.0, 3.0), (2700.0, 3.0)].map(|(hz, q)| Filter::new(hz, q));
    render(1.75, |t| {
        let inhale = swell(t, 0.55) * (0.65 + 0.35 * (TAU * 11.0 * t).sin());
        let exhale = swell(t - 0.75, 1.0) * 0.8;
        let white = noise.next();
        mouth[0].band(white) * exhale
            + mouth[1].band(white) * (inhale * 0.7 + exhale * 0.4)
            + mouth[2].band(white) * inhale * 0.35
    })
}

/// A lake that cracks a long way off. High pitches arrive first.
fn far_ice() -> Wave {
    let mut phase = 0.0;
    let crack = render(0.9, |t| {
        phase += (120.0 + 900.0 * (-t / 0.05).exp()) / RATE as f32;
        (TAU * phase).sin() * pluck(t, 0.002, 0.13)
    });
    muffle(echo(crack, 2.2, 700.0, 0.7), 1100.0)
}

/// The throat of a stranger: dry clicks in quick succession.
fn rattle_of_ice(seconds: f32, pulses: impl Fn(f32) -> f32, hz: f32) -> Wave {
    let clicks = creak(
        200,
        seconds,
        &[(hz, 5.0), (hz * 1.9, 6.0), (hz * 3.3, 7.0)],
        pulses,
    );
    let breath = hiss(202, seconds, hz * 1.4, 1.2, |t| swell(t, seconds));
    layer([(0.0, 1.0, clicks), (0.0, 0.3, breath)])
}

fn bells(seconds: f32, seed: u64) -> Wave {
    let mut noise = Noise::new(seed);
    let mut mixed = Wave::new();
    for bell in [1.0, 1.122, 0.891] {
        let ring = strike(&[
            (1660.0 * bell, 0.16, 1.0),
            (3370.0 * bell, 0.1, 0.5),
            (4890.0 * bell, 0.05, 0.35),
        ]);
        let mut at = noise.unit() * 0.05;
        while at < seconds {
            let gain = (1.0 - at / seconds) * (0.4 + 0.6 * noise.unit());
            add(&mut mixed, at, gain, &ring);
            at += 0.07 + 0.1 * noise.unit();
        }
    }
    mixed
}

fn static_air(seed: u64, seconds: f32, envelope: impl Fn(f32) -> f32) -> Wave {
    hiss(seed, seconds, 1350.0, 0.7, envelope)
}

/// What is left of a sound after a small speaker and a wall.
fn over_the_air(wave: Wave) -> Wave {
    let mut speaker = Filter::new(420.0, 0.7);
    muffle(wave.into_iter().map(|x| speaker.high(x)).collect(), 1900.0)
}

fn paper(seed: u64, seconds: f32) -> Wave {
    grit(seed, seconds, 0.0014, (2600.0, 0.6), |t| {
        1800.0 * swell(t, seconds)
    })
}

fn steel_on_steel(pitch: f32) -> Wave {
    strike(&[
        (870.0 * pitch, 0.05, 0.7),
        (1940.0 * pitch, 0.08, 1.0),
        (3310.0 * pitch, 0.05, 0.6),
        (205.0, 0.03, 0.8),
    ])
}

fn latch(pitch: f32) -> Wave {
    strike(&[
        (420.0 * pitch, 0.022, 1.0),
        (1310.0 * pitch, 0.018, 0.6),
        (2600.0 * pitch, 0.012, 0.3),
    ])
}

fn knock(hz: f32) -> Wave {
    strike(&[(hz, 0.022, 1.0), (hz * 2.4, 0.012, 0.4)])
}

fn door_runs(seconds: f32) -> Wave {
    let run = hiss(70, seconds, 240.0, 0.8, |t| {
        swell(t, seconds) * (0.6 + 0.4 * wander(t, 0.07, 1.0))
    });
    let rollers = creak(71, seconds, &[(330.0, 4.0), (760.0, 5.0)], |t| {
        24.0 + 30.0 * swell(t, seconds)
    });
    layer([(0.0, 1.0, run), (0.0, 0.5, rollers)])
}

fn splinters(seed: u64, seconds: f32) -> Wave {
    grit(seed, seconds, 0.004, (1150.0, 0.7), |t| {
        420.0 * pluck(t, 0.002, seconds * 0.22)
    })
}

impl Cue {
    fn make(self) -> Wave {
        match self {
            Cue::MenuOpen => layer([(0.0, 1.0, paper(300, 0.13)), (0.12, 0.6, paper(301, 0.09))]),
            Cue::MenuClose => layer([(0.0, 1.0, paper(302, 0.1)), (0.09, 0.3, knock(190.0))]),
            Cue::MenuMove => layer([(0.0, 1.0, knock(760.0)), (0.0, 0.3, paper(303, 0.03))]),
            Cue::MenuConfirm => layer([
                (0.0, 1.0, knock(210.0)),
                (0.004, 0.45, paper(304, 0.06)),
                (0.05, 0.25, knock(520.0)),
            ]),
            Cue::MenuRefuse => layer([(0.0, 1.0, knock(128.0)), (0.11, 0.8, knock(116.0))]),
            Cue::StepOut => layer([
                (0.0, 0.5, latch(1.0)),
                (0.05, 0.9, door_runs(0.42)),
                (0.46, 0.7, latch(0.8)),
                (0.2, 0.6, hiss(310, 1.1, 520.0, 0.7, |t| swell(t, 1.1))),
            ]),
            Cue::StepIn => layer([
                (0.0, 0.7, door_runs(0.34)),
                (0.33, 1.0, thud(74.0, 0.09)),
                (0.33, 0.5, latch(0.75)),
                (0.46, 0.35, latch(1.1)),
            ]),
            Cue::DoorStuck => layer([
                (0.0, 0.8, latch(0.7)),
                (0.0, 0.6, thud(105.0, 0.03)),
                (0.13, 1.0, latch(0.66)),
                (0.24, 0.6, latch(0.72)),
            ]),
            Cue::DoorGives => layer([
                (
                    0.0,
                    0.5,
                    creak(320, 0.3, &[(520.0, 9.0), (1370.0, 14.0)], |t| {
                        80.0 + 300.0 * t
                    }),
                ),
                (0.27, 1.0, splinters(321, 0.3)),
                (0.27, 0.7, steel_on_steel(0.6)),
                (0.42, 0.9, thud(68.0, 0.12)),
            ]),
            Cue::CarOpens => layer([
                (0.0, 0.5, pipe()),
                (0.22, 0.6, pipe()),
                (0.5, 0.8, splinters(330, 0.25)),
                (0.62, 1.0, door_runs(0.6)),
                (1.2, 0.8, thud(70.0, 0.1)),
            ]),
            Cue::Repair => layer([
                (0.0, 0.7, steel_on_steel(1.0)),
                (0.27, 1.0, steel_on_steel(0.97)),
                (0.56, 0.85, steel_on_steel(1.02)),
            ]),
            Cue::LookAt => layer([
                (0.0, 1.0, hiss(340, 0.13, 780.0, 0.7, |t| swell(t, 0.13))),
                (0.07, 0.5, knock(240.0)),
            ]),
            Cue::Found => layer([
                (
                    0.0,
                    0.5,
                    grit(350, 0.2, 0.003, (1700.0, 0.7), |t| 800.0 * swell(t, 0.2)),
                ),
                (
                    0.12,
                    0.8,
                    strike(&[(1180.0, 0.05, 1.0), (2770.0, 0.04, 0.5)]),
                ),
                (
                    0.22,
                    1.0,
                    strike(&[(1570.0, 0.07, 1.0), (3690.0, 0.05, 0.4)]),
                ),
            ]),
            Cue::Empty => layer([
                (
                    0.0,
                    1.0,
                    strike(&[(148.0, 0.07, 1.0), (392.0, 0.05, 0.6), (655.0, 0.04, 0.35)]),
                ),
                (0.16, 0.5, strike(&[(141.0, 0.06, 1.0), (377.0, 0.05, 0.6)])),
            ]),
            Cue::PickUp => layer([
                (0.0, 1.0, hiss(360, 0.16, 1100.0, 0.7, |t| swell(t, 0.16))),
                (0.1, 0.6, knock(330.0)),
            ]),
            Cue::Drop => layer([
                (0.0, 1.0, thud(82.0, 0.05)),
                (
                    0.0,
                    0.6,
                    grit(370, 0.2, 0.003, (1000.0, 0.6), |t| {
                        1800.0 * pluck(t, 0.01, 0.05)
                    }),
                ),
            ]),
            Cue::Swing => {
                let (mut noise, mut filter) = (Noise::new(380), Filter::new(400.0, 1.6));
                render(0.26, |t| {
                    filter.tune(350.0 + 900.0 * swell(t, 0.26), 1.6);
                    filter.band(noise.next()) * swell(t, 0.26).powi(2)
                })
            }
            Cue::Hit => layer([
                (0.0, 1.0, thud(88.0, 0.05)),
                (0.0, 0.9, splinters(390, 0.16)),
                (
                    0.0,
                    0.5,
                    hiss(391, 0.08, 700.0, 0.7, |t| pluck(t, 0.001, 0.016)),
                ),
            ]),
            Cue::Smash => layer([
                (
                    0.0,
                    0.7,
                    strike(&[(172.0, 0.04, 1.0), (389.0, 0.03, 0.8), (743.0, 0.02, 0.5)]),
                ),
                (0.0, 1.0, splinters(400, 0.45)),
                (0.13, 0.4, knock(480.0)),
                (0.24, 0.25, knock(610.0)),
            ]),
            Cue::FlareLit => layer([
                (0.0, 0.5, grit(410, 0.14, 0.002, (3000.0, 0.8), |_| 3000.0)),
                (
                    0.13,
                    1.0,
                    hiss(411, 0.9, 2900.0, 0.6, |t| pluck(t, 0.03, 0.22)),
                ),
                (
                    0.13,
                    0.8,
                    hiss(412, 0.6, 260.0, 0.8, |t| pluck(t, 0.02, 0.12)),
                ),
            ]),
            Cue::FireLit => layer([
                (0.0, 0.5, grit(420, 0.1, 0.002, (2600.0, 0.8), |_| 2200.0)),
                (
                    0.16,
                    1.0,
                    hiss(421, 0.9, 210.0, 0.7, |t| pluck(t, 0.07, 0.18)),
                ),
                (
                    0.2,
                    0.5,
                    grit(422, 0.8, 0.0015, (2400.0, 0.8), |t| {
                        90.0 * pluck(t, 0.05, 0.3)
                    }),
                ),
            ]),
            Cue::FireOut => layer([
                (0.0, 1.0, sigh(1.1)),
                (
                    0.5,
                    0.3,
                    strike(&[(900.0, 0.02, 1.0), (2100.0, 0.015, 0.5)]),
                ),
            ]),
            Cue::BellSet => layer([
                (0.0, 0.7, hiss(430, 0.18, 1400.0, 0.7, |t| swell(t, 0.18))),
                (0.12, 1.0, muffle(bells(0.22, 431), 2600.0)),
            ]),
            Cue::BellRings => bells(1.15, 432),
            Cue::Grabbed => layer([
                (0.0, 1.0, thud(64.0, 0.1)),
                (
                    0.0,
                    0.7,
                    hiss(440, 0.3, 850.0, 0.6, |t| pluck(t, 0.004, 0.06)),
                ),
                (0.03, 0.8, rattle_of_ice(0.5, |_| 62.0, 900.0)),
            ]),
            Cue::StrangerFalls => layer([
                (0.0, 0.6, rattle_of_ice(0.5, |t| 60.0 - 90.0 * t, 560.0)),
                (
                    0.12,
                    1.0,
                    grit(450, 1.1, 0.004, (900.0, 0.5), |t| {
                        1500.0 * pluck(t, 0.03, 0.26)
                    }),
                ),
                (0.2, 0.7, thud(60.0, 0.11)),
            ]),
            Cue::CopyBurns => {
                let (mut kettle, mut rough) = (0.0_f32, Noise::new(460));
                let scream = render(1.7, |t| {
                    let hz = 700.0 + 950.0 * (t / 0.8).min(1.0) + 22.0 * (TAU * 7.0 * t).sin();
                    kettle += hz * (1.0 + 0.12 * rough.next()) / RATE as f32;
                    ((TAU * kettle).sin() + 0.35 * (TAU * kettle * 2.0).sin())
                        * swell(t, 1.7).powf(0.7)
                });
                layer([
                    (0.0, 0.5, scream),
                    (
                        0.0,
                        1.0,
                        hiss(461, 1.7, 2200.0, 0.7, |t| pluck(t, 0.02, 0.35)),
                    ),
                    (
                        0.0,
                        0.8,
                        hiss(462, 1.2, 260.0, 0.7, |t| pluck(t, 0.03, 0.25)),
                    ),
                ])
            }
            Cue::CopyRises => layer([
                (0.0, 0.8, splinters(470, 0.35)),
                (0.1, 1.0, creak(471, 1.0, &WOOD, |t| 22.0 + 70.0 * t * t)),
                (0.35, 0.8, rattle_of_ice(0.8, |t| 26.0 + 20.0 * t, 480.0)),
            ]),
            Cue::LostBelonging => layer([
                (0.0, 0.9, splinters(480, 0.4)),
                (0.02, 1.0, thud(70.0, 0.1)),
                (
                    0.3,
                    0.45,
                    strike(&[(110.0, 0.32, 1.0), (164.0, 0.26, 0.5), (220.0, 0.12, 0.25)]),
                ),
            ]),
            // A click, the air, three notes. All of it has to come through a door.
            Cue::RadioOpens => {
                let note = |hz: f32| strike(&[(hz, 0.2, 1.0), (hz * 2.76, 0.07, 0.3)]);
                over_the_air(layer([
                    (0.0, 0.8, knock(420.0)),
                    (0.02, 0.5, static_air(440, 2.2, |t| pluck(t, 0.05, 0.4))),
                    (0.25, 0.8, note(784.0)),
                    (0.55, 0.8, note(659.0)),
                    (0.85, 1.0, note(988.0)),
                ]))
            }
            Cue::RadioSpeaks => {
                let air = |t: f32| (0.35 + 0.65 * wander(t, 0.37, 1.0)) * swell(t, 2.6).sqrt();
                over_the_air(static_air(441, 2.6, air))
            }
            Cue::RadioCloses => over_the_air(layer([
                (0.0, 0.6, static_air(442, 0.32, |t| (t / 0.04).min(1.0))),
                (0.32, 1.0, knock(360.0)),
            ])),
            Cue::Lurch => layer([
                (0.0, 1.0, thud(49.0, 0.16)),
                (0.02, 0.6, muffle(coupler(0.8), 1300.0)),
                (0.14, 0.4, muffle(coupler(0.9), 1100.0)),
                (0.1, 0.5, creak(490, 0.8, &WOOD, |t| 60.0 - 40.0 * t)),
            ]),
            Cue::Collapse => {
                let fall = layer([
                    (
                        0.0,
                        0.8,
                        grit(500, 0.5, 0.004, (800.0, 0.6), |t| {
                            2000.0 * pluck(t, 0.04, 0.1)
                        }),
                    ),
                    (0.05, 1.0, thud(56.0, 0.13)),
                    (0.35, 0.4, thud(50.0, 0.1)),
                    (0.3, 0.35, hiss(501, 1.6, 300.0, 0.8, |t| swell(t, 1.6))),
                ]);
                muffle(fall, 900.0)
            }
        }
    }
}
