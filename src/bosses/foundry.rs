//! The big one of the casting yard, a furnace on two legs. It pours slag in lanes that go on burning,
//! slams the ground so that a wave runs out of it, and charges. Whoever stands so that it charges into
//! something solid cracks it open. From half its health on it runs hot: faster, with fire in its steps,
//! but it has to let the steam out.

use bevy::prelude::*;

use super::{Bout, Omen, Reach, omen};
use crate::{
    art::{Art, creatures::Act},
    effects::{Effects, Particle, Say, flash, speck, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    player::{Player, hurt},
    run::{Run, Toll},
    sound::{By, Cue, CueAt},
    stops::AtStop,
    strangers::{Breed, LOSES_SIGHT, Stranger},
};

// The steps of its moves.
const WALKS: u8 = 0;
const POURS: u8 = 1;
const COOLS: u8 = 2;
const AIMS: u8 = 3;
const CHARGES: u8 = 4;
const LIFTS: u8 = 5;
const SLAMS: u8 = 6;
const OPEN: u8 = 7;

/// The share of its health from which on it runs hot, and how much faster it is then.
pub(super) const HOT: f32 = 0.5;
const HASTE: f32 = 1.1;
/// Seconds between two moves, cold and hot.
const RESTS: [f32; 2] = [1.3, 0.7];
/// Seconds that it stands open: after a slam or a charge into nothing, when it has cracked, and to vent
/// after so many moves while it is hot.
const PANTS: f32 = 2.0;
const CRACKED: f32 = 3.0;
const VENTS: f32 = 3.0;
const VENTS_AFTER: u32 = 3;
/// How much more a hit takes out of a boss that stands open.
pub(super) const WHILE_OPEN: f32 = 1.5;

/// Seconds of warning, tiles and damage.
const POUR: (f32, f32, f32) = (0.9, 8.0, 16.0);
const FAN: f32 = 0.45;
const LANE: f32 = 0.55;
const CHARGE: (f32, f32, f32) = (0.9, 9.0, 24.0);
const SHOULDERS: f32 = 0.95;
const CHARGE_SPEED: f32 = 14.0;
/// It has run into something when it gets less far than this share of a step.
const RUNS_INTO: f32 = 0.7;
const SLAM: (f32, f32, f32) = (0.9, 2.5, 24.0);
/// The wave that runs out of the slam. Whoever has just got out goes back in, or farther away.
const WAVE: (f32, f32, f32) = (0.75, 4.4, 16.0);
/// Closer than this it slams.
const SLAMS_FROM: f32 = 2.7;

const SLAG_BURNS: f32 = 6.0;
const STEP_BURNS: f32 = 3.0;
const STEPS_APART: f32 = 0.95;
/// Seconds before a burning step hurts, so that nobody is surprised by it.
const CATCHES_FIRE: f32 = 0.6;
const BURN: f32 = 6.0;
const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.1);

/// Ground that burns for a while.
#[derive(Component, Clone, Copy)]
pub struct Slag {
    reach: Reach,
    waits: f32,
    left: f32,
}

#[cfg(test)]
impl Slag {
    pub fn holds(self, from: Vec2, at: Vec2) -> bool {
        self.reach.holds(from, at)
    }
}

/// Everybody who can be a target, by seat: who stands outside and on their feet.
pub(super) fn targets<'a>(
    run: &mut Run,
    players: impl Iterator<Item = (&'a Player, &'a Pos)>,
) -> Vec<(usize, Vec2)> {
    let turn = run.turn();
    let mut found = Vec::new();
    for (player, at) in players {
        run.turn_to(player.who);
        if !player.aboard && player.leap.is_none() && run.me.fallen.is_none() {
            found.push((player.who, at.tile));
        }
    }
    run.turn_to(turn);
    found.sort_by_key(|(who, _)| *who);
    found
}

/// Somebody else each time, of those it can still see.
pub(super) fn target(targets: &[(usize, Vec2)], from: Vec2, count: u32) -> Option<Vec2> {
    let near = targets
        .iter()
        .filter(|(_, at)| at.distance(from) < LOSES_SIGHT);
    let near: Vec<Vec2> = near.map(|(_, at)| *at).collect();
    near.get(count as usize % near.len().max(1)).copied()
}

/// How far a straight line gets before a wall.
pub(super) fn free_way(ground: &Ground, from: Vec2, way: Vec2, far: f32) -> f32 {
    let wall = ground.wall_between(from, from + way * far);
    wall.map_or(far, |at| from.distance(at))
}

/// Sets the ground on fire.
fn lay(commands: &mut Commands, art: &Art, at: Vec2, slag: Slag) {
    const APART: f32 = 0.4;
    let places: Vec<Vec2> = match slag.reach {
        Reach::Lane { along, half } => {
            let count = (along.length() / APART).ceil().max(1.0) as u32;
            let side = along.normalize_or_zero().perp() * half;
            (0..=count)
                .flat_map(|index| {
                    let on = along * (index as f32 / count as f32);
                    // Uneven, but the same everywhere.
                    let shift = (index * 5 % 7) as f32 / 7.0 - 0.5;
                    [-0.8, -0.25, 0.3, 0.85].map(|aside| on + side * (aside + shift * 0.3))
                })
                .collect()
        }
        Reach::Circle(far) | Reach::Ring(_, far) => (0..7)
            .map(|index| Vec2::from_angle(index as f32 * 2.4) * far * (0.25 + 0.1 * index as f32))
            .collect(),
    };
    for (index, place) in places.iter().enumerate() {
        let bright = 1.4 + (index % 3) as f32 * 0.6;
        let color = Color::srgb(bright, bright * 0.38, 0.08);
        commands.spawn((
            speck(art, color, 2.0 + (index % 3) as f32),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: slag.left - (index % 5) as f32 * 0.15,
            },
            Pos::at(at + *place, 1.0),
            Layer::NearSide,
            Nudge(-0.5),
        ));
    }
    for place in places.iter().step_by(9) {
        let power = 0.9;
        flash(
            commands,
            Pos::at(at + *place, 0.0),
            FIRE,
            46.0,
            power,
            slag.left,
        );
    }
    commands.spawn((crate::InRun, AtStop, slag, Pos::at(at, 0.0)));
}

/// The slag cools down, and burns whoever stands in it.
fn burn(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    effects: &mut Effects,
    (say, cues): (&mut MessageWriter<Say>, &mut MessageWriter<By>),
    slags: &mut Query<(Entity, &mut Slag, &Pos), (Without<Player>, Without<Stranger>)>,
    players: &mut Query<(&mut Player, &Pos), Without<Stranger>>,
    dt: f32,
) {
    let mut hot = Vec::new();
    for (entity, mut slag, at) in slags.iter_mut() {
        slag.waits -= dt;
        slag.left -= dt;
        if slag.left <= 0.0 {
            commands.entity(entity).despawn();
        } else if slag.waits <= 0.0 {
            hot.push((slag.reach, at.tile));
        }
    }
    if hot.is_empty() {
        return;
    }
    let turn = run.turn();
    let mut people: Vec<_> = players.iter_mut().collect();
    people.sort_by_key(|(player, _)| player.who);
    for (mut player, at) in people {
        let is_in_it = hot.iter().any(|(reach, from)| reach.holds(*from, at.tile));
        if player.aboard || !is_in_it {
            continue;
        }
        run.turn_to(player.who);
        let damage = (BURN, Toll::Strangers);
        hurt(
            commands,
            art,
            run,
            &mut player,
            effects,
            say,
            cues,
            *at,
            damage,
            Vec2::ZERO,
        );
    }
    run.turn_to(turn);
}

pub(super) fn fight(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    (mut say, mut cues, mut cues_there): (
        MessageWriter<Say>,
        MessageWriter<By>,
        MessageWriter<CueAt>,
    ),
    mut bosses: Query<(&mut Stranger, &mut Pos, &mut Bout), Without<Player>>,
    mut players: Query<(&mut Player, &Pos), Without<Stranger>>,
    mut slags: Query<(Entity, &mut Slag, &Pos), (Without<Player>, Without<Stranger>)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    burn(
        &mut commands,
        &art,
        &mut run,
        &mut effects,
        (&mut say, &mut cues),
        &mut slags,
        &mut players,
        dt,
    );
    if !run.is_docked() {
        return;
    }
    for (mut boss, mut pos, mut bout) in &mut bosses {
        if boss.breed != Breed::Smelter || boss.health() <= 0.0 {
            continue;
        }
        let people = targets(&mut run, players.iter());
        if bout.phase == 0 && boss.health_share() < HOT {
            bout.phase = 1;
            bout.count = 0;
            boss.haste = HASTE;
            effects.jolt(8.0);
            cues_there.write(Cue::BoilerWarns.at(pos.tile));
            say.write(Say::new("It runs hot. Hit it while it vents."));
        }
        let is_hot = bout.phase > 0;
        let is_open = bout.step == OPEN;
        boss.set_boss_resistance(if is_open { WHILE_OPEN } else { 1.0 });
        bout.clock -= dt;
        let is_due = bout.clock <= 0.0;
        // What comes after this step, and for how long.
        let mut next = None;
        match bout.step {
            WALKS => {
                boss.rouse();
                if is_hot && pos.tile.distance(bout.aim) > STEPS_APART {
                    bout.aim = pos.tile;
                    let slag = Slag {
                        reach: Reach::Circle(0.45),
                        waits: CATCHES_FIRE,
                        left: STEP_BURNS,
                    };
                    lay(&mut commands, &art, pos.tile, slag);
                }
                let prey = target(&people, pos.tile, bout.count);
                let Some(at) = prey.filter(|at| is_due && ground.is_clear(pos.tile, *at)) else {
                    continue;
                };
                let way = (at - pos.tile).normalize_or(Vec2::Y);
                boss.facing = way;
                bout.count += 1;
                next = Some(if pos.tile.distance(at) < SLAMS_FROM {
                    let (left, far, damage) = SLAM;
                    let blow = Omen {
                        reach: Reach::Circle(far),
                        left,
                        damage,
                        push: 8.0,
                    };
                    omen(&mut commands, &art, pos.tile, blow);
                    cues_there.write(Cue::Roars.at(pos.tile));
                    (LIFTS, left)
                } else if bout.count.is_multiple_of(2) {
                    let (left, far, damage) = CHARGE;
                    // What stands in the way stops it, and that is what one wants.
                    let along = way * free_way(&ground, pos.tile, way, far);
                    bout.aim = along;
                    let blow = Omen {
                        reach: Reach::Lane {
                            along,
                            half: SHOULDERS,
                        },
                        left,
                        damage,
                        push: 10.0,
                    };
                    omen(&mut commands, &art, pos.tile, blow);
                    cues_there.write(Cue::Roars.at(pos.tile));
                    (AIMS, left - 0.1)
                } else {
                    let (left, far, damage) = POUR;
                    bout.aim = way;
                    for way in pours(way, is_hot) {
                        let along = way * free_way(&ground, pos.tile, way, far);
                        let blow = Omen {
                            reach: Reach::Lane { along, half: LANE },
                            left,
                            damage,
                            push: 3.0,
                        };
                        omen(&mut commands, &art, pos.tile, blow);
                    }
                    cues_there.write(Cue::ValveOpens.at(pos.tile));
                    (POURS, left)
                });
            }
            POURS => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due {
                    for way in pours(bout.aim, is_hot) {
                        let slag = Slag {
                            reach: Reach::Lane {
                                along: way * free_way(&ground, pos.tile, way, POUR.1),
                                half: LANE,
                            },
                            // The blow itself comes first.
                            waits: 0.3,
                            left: SLAG_BURNS,
                        };
                        lay(&mut commands, &art, pos.tile, slag);
                    }
                    cues_there.write(Cue::FireFlares.at(pos.tile));
                    next = Some((COOLS, 0.7));
                }
            }
            COOLS => {
                boss.perform_as(Act::Attack, 0.1);
                if is_due {
                    next = Some(rest(&bout, 0.0));
                }
            }
            AIMS => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due {
                    // A little farther than the mark, so that it does meet what ends it.
                    next = Some((CHARGES, (bout.aim.length() + 0.6) / CHARGE_SPEED));
                }
            }
            CHARGES => {
                boss.perform_as(Act::Rush, 0.1);
                let wanted = bout.aim.normalize_or_zero() * CHARGE_SPEED * dt;
                let got = boss.slip(&ground, &mut pos, wanted);
                if got < wanted.length() * RUNS_INTO {
                    effects.jolt(9.0);
                    cues_there.write(Cue::Boom.at(pos.tile));
                    let sparks = Color::srgb(2.2, 0.9, 0.3);
                    spray(&mut commands, &art, *pos, Layer::NearSide, sparks, 40);
                    say.write(Say::new("It has cracked. Now."));
                    next = Some((OPEN, CRACKED));
                } else if is_due {
                    next = Some(rest(&bout, PANTS));
                }
            }
            LIFTS => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due {
                    let (left, far, damage) = WAVE;
                    let blow = Omen {
                        reach: Reach::Ring(SLAM.1, far),
                        left,
                        damage,
                        push: 5.0,
                    };
                    omen(&mut commands, &art, pos.tile, blow);
                    effects.jolt(6.0);
                    cues_there.write(Cue::Lands.at(pos.tile));
                    next = Some((SLAMS, left));
                }
            }
            SLAMS => {
                boss.perform_as(Act::Attack, 0.1);
                if is_due {
                    next = Some(rest(&bout, PANTS));
                }
            }
            _ => {
                steam(&mut commands, &art, *pos, bout.clock, dt);
                if is_due {
                    next = Some(rest(&bout, 0.0));
                }
            }
        }
        if let Some((step, clock)) = next {
            if step == OPEN {
                boss.stagger(clock);
                cues_there.write(Cue::BoilerVents.at(pos.tile));
            }
            if step == WALKS {
                bout.aim = pos.tile;
            }
            (bout.step, bout.clock) = (step, clock);
        }
    }
}

/// Which ways it pours: one lane, and three with room between them while it is hot.
fn pours(way: Vec2, is_hot: bool) -> impl Iterator<Item = Vec2> {
    let turns: &[f32] = if is_hot { &[0.0, -FAN, FAN] } else { &[0.0] };
    turns
        .iter()
        .map(move |turn| Vec2::from_angle(*turn).rotate(way))
}

/// What follows a move: it stands open for so long, or walks on. While it is hot it has to vent.
fn rest(bout: &Bout, open: f32) -> (u8, f32) {
    let is_hot = bout.phase > 0;
    if is_hot && bout.step != OPEN && bout.count.is_multiple_of(VENTS_AFTER) {
        (OPEN, VENTS)
    } else if open > 0.0 {
        (OPEN, open)
    } else {
        (WALKS, RESTS[usize::from(is_hot)])
    }
}

/// White steam out of its seams while it stands open.
fn steam(commands: &mut Commands, art: &Art, at: Pos, clock: f32, dt: f32) {
    const EVERY: f32 = 0.06;
    let puff = (clock / EVERY).floor();
    if puff == ((clock + dt) / EVERY).floor() {
        return;
    }
    let way = Vec2::from_angle(puff * 2.4);
    commands.spawn((
        speck(art, Color::srgba(0.86, 0.9, 0.95, 0.7), 5.0),
        Particle {
            drift: way * 1.4,
            rise: 42.0,
            gravity: 0.0,
            left: 0.7,
        },
        Pos::at(at.tile + way * 0.5, 34.0),
        Layer::NearSide,
        Nudge(1.0),
    ));
}
