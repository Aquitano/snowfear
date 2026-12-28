//! The big one of the observatory, with an instrument where its head was. It marks where stars will fall:
//! first where people are, then where they are going. They do not come through a roof, but its beam comes
//! through a door. A gust spoils its aim and opens its guard. When little is left of it, it calls down a
//! whole pattern with one gap, and the gap moves.

use bevy::prelude::*;

use super::{
    Bout, Omen, Reach,
    foundry::{WHILE_OPEN, free_way, target, targets},
    omen,
};
use crate::{
    art::{Art, creatures::Act},
    effects::{Effects, Particle, Say, flash, speck},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    player::Player,
    run::{Run, SEATS},
    sound::{Cue, CueAt},
    strangers::{Breed, Stranger},
};

// The steps of its moves.
const ROAMS: u8 = 0;
const CALLS: u8 = 1;
const AIMS: u8 = 2;
const SHINES: u8 = 3;
const WEAVES: u8 = 4;
const OPEN: u8 = 5;

const SPEED: f32 = 2.4;
/// It wants to be this far away, in tiles.
const KEEPS: std::ops::Range<f32> = 4.2..6.6;
const RESTS: f32 = 1.3;
/// Seconds that it stands open after a move, after the pattern, and when a gust hits it.
const LOWERS: f32 = 2.0;
const SPENT: f32 = 2.8;
const BLOWN: f32 = 2.6;
/// The share of its health from which on it knows the pattern.
pub(super) const DESPERATE: f32 = 0.4;

/// Seconds of warning, tiles and damage.
const STAR: (f32, f32, f32) = (1.0, 1.3, 16.0);
/// Seconds from one star to the next, and how many, before and after.
const STARS_EVERY: f32 = 0.5;
const STARS: [u8; 2] = [4, 6];
/// How far ahead of somebody it looks, in seconds, and their fastest way that counts.
const FORESEES: f32 = 0.9;
const FASTEST: f32 = 4.5;
/// Where the wind takes its stars.
const BLOWS: Vec2 = Vec2::new(2.6, 1.6);
const BEAM: (f32, f32, f32) = (1.0, 14.0, 20.0);
const BEAM_AGAIN: f32 = 0.8;
const BEAM_WIDE: f32 = 0.42;

/// The pattern: so many circles around one in the middle, in this many waves.
const AROUND: usize = 8;
const FAR: f32 = 2.6;
const MIDDLE: f32 = 1.45;
const WAVES: u8 = 4;
const FIRST_WAVE: f32 = 1.4;
const WAVE: f32 = 1.05;
const WAVE_DAMAGE: f32 = 14.0;

const STARLIGHT: Vec3 = Vec3::new(0.55, 0.75, 1.0);

/// What it knows of the sky and of the people under it.
#[derive(Component, Default)]
pub struct Sky {
    was: [Vec2; SEATS],
    /// Tiles per second of everybody.
    drift: [Vec2; SEATS],
    /// Stars or waves of this move so far.
    fallen: u8,
    is_blown: bool,
}

impl Sky {
    fn watch(&mut self, people: &[(usize, Vec2)], dt: f32) {
        for &(who, at) in people {
            let drift = (at - self.was[who]) / dt;
            self.was[who] = at;
            // Somebody who jumped out of a door has not run that fast.
            let drift = drift.clamp_length_max(FASTEST);
            self.drift[who] = self.drift[who].lerp(drift, (6.0 * dt).min(1.0));
        }
    }
}

/// Which circle of the pattern is left out in each wave. It goes to and fro by one or two.
fn gap(wave: u8, count: u32) -> usize {
    let begins = count as usize * 3;
    let steps = [0, 1, 2, 1, 2];
    (begins + steps[usize::from(wave) % steps.len()]) % AROUND
}

fn place_in_the_pattern(index: usize) -> Vec2 {
    Vec2::from_angle(index as f32 / AROUND as f32 * std::f32::consts::TAU) * FAR
}

/// One star, unless there is a roof that would keep it off.
fn drop_star(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    at: Vec2,
    (left, far, damage): (f32, f32, f32),
) {
    let near = far.ceil() as i32;
    let middle = at.floor().as_ivec2();
    let is_under_a_roof = (-near..=near).any(|x| {
        (-near..=near).any(|y| {
            let cell = middle + IVec2::new(x, y);
            let nearest = at.clamp(cell.as_vec2(), cell.as_vec2() + 1.0);
            ground.indoors.contains(&cell) && nearest.distance(at) <= far
        })
    });
    if is_under_a_roof {
        return;
    }
    let blow = Omen {
        reach: Reach::Circle(far),
        left,
        damage,
        push: 4.0,
    };
    omen(commands, art, at, blow);
    // One sees it come down, with a tail.
    const FALLS: f32 = 260.0;
    for tail in 0..4 {
        let bright = 2.6 - tail as f32 * 0.5;
        commands.spawn((
            speck(
                art,
                Color::srgb(bright * 0.7, bright * 0.85, bright),
                5.0 - tail as f32,
            ),
            Particle {
                drift: Vec2::ZERO,
                rise: -FALLS,
                gravity: 0.0,
                left: left + tail as f32 * 0.03,
            },
            Pos::at(at, FALLS * left + tail as f32 * 8.0),
            Layer::NearSide,
            Nudge(1.0),
        ));
    }
}

pub(super) fn fight(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut bosses: Query<
        (Entity, &mut Stranger, &mut Pos, &mut Bout, Option<&mut Sky>),
        Without<Player>,
    >,
    players: Query<(&Player, &Pos), Without<Stranger>>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || !run.is_docked() {
        return;
    }
    for (entity, mut boss, mut pos, mut bout, sky) in &mut bosses {
        if boss.breed != Breed::Stargazer || boss.health() <= 0.0 {
            continue;
        }
        let Some(mut sky) = sky else {
            commands.entity(entity).insert(Sky::default());
            continue;
        };
        let people = targets(&mut run, players.iter());
        sky.watch(&people, dt);
        if bout.phase == 0 && boss.health_share() < DESPERATE {
            bout.phase = 1;
            effects.jolt(8.0);
            cues.write(Cue::Roars.at(pos.tile));
            say.write(Say::new("The whole sky comes down. Look for the gap."));
        }
        let is_in = |at: Vec2| ground.indoors.contains(&at.floor().as_ivec2());
        let is_blown = run.observatory_gust && !is_in(pos.tile);
        let is_open = bout.step == OPEN || is_blown;
        boss.set_boss_resistance(if is_open { WHILE_OPEN } else { 1.0 });
        bout.clock -= dt;
        let mut next = None;
        if is_blown && !std::mem::replace(&mut sky.is_blown, is_blown) {
            // Whatever it was about to do is off.
            next = Some((OPEN, BLOWN));
        }
        sky.is_blown = is_blown;
        let is_due = bout.clock <= 0.0;
        match bout.step {
            _ if next.is_some() => {}
            ROAMS => {
                let Some(at) = target(&people, pos.tile, bout.count) else {
                    boss.perform_as(Act::Idle, 0.1);
                    continue;
                };
                let is_clear = ground.is_clear(pos.tile, at);
                let away = at - pos.tile;
                let far = away.length();
                let way = if !is_clear || far > KEEPS.end {
                    let goal = ground.waypoint(pos.tile, at, false, None);
                    goal.map_or(Vec2::ZERO, |goal| goal - pos.tile)
                } else if far < KEEPS.start {
                    -away
                } else {
                    away.perp()
                        * if bout.count.is_multiple_of(2) {
                            0.6
                        } else {
                            -0.6
                        }
                };
                let step = way.normalize_or_zero() * SPEED * dt;
                // It goes in after nobody, but through a hut to somebody behind it.
                let is_shut_out = is_in(at) && is_in(pos.tile + step * 12.0);
                let walks = !is_shut_out && step != Vec2::ZERO;
                if walks {
                    boss.slip(&ground, &mut pos, step);
                }
                boss.facing = if is_clear { away } else { way }.normalize_or(Vec2::Y);
                boss.perform_as(if walks { Act::Walk } else { Act::Idle }, 0.1);
                if !is_due {
                    continue;
                }
                let is_everybody_in = people.iter().all(|(_, at)| is_in(*at));
                let may_shine = is_clear && !is_blown;
                let kind = bout.count % 3;
                next = if bout.phase > 0 && kind == 2 && !is_everybody_in {
                    bout.aim = at;
                    Some((WEAVES, 0.0))
                } else if (is_in(at) || kind == 1) && may_shine {
                    bout.aim = aim_beam(&mut commands, &art, &ground, pos.tile, at, BEAM.0);
                    cues.write(Cue::WheelTurns.at(pos.tile));
                    Some((AIMS, BEAM.0))
                } else if !is_everybody_in {
                    Some((CALLS, 0.0))
                } else {
                    None
                };
                if next.is_some() {
                    bout.count += 1;
                    sky.fallen = 0;
                }
            }
            CALLS => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due && sky.fallen < STARS[usize::from(bout.phase)] {
                    let foresees = sky.fallen % 2 == 1;
                    for &(who, at) in &people {
                        let ahead = if foresees { sky.drift[who] } else { Vec2::ZERO };
                        let blown = if is_blown { BLOWS } else { Vec2::ZERO };
                        let at = ground.slide(at, ahead * FORESEES, false) + blown;
                        drop_star(&mut commands, &art, &ground, at, STAR);
                    }
                    cues.write(Cue::Clicks.at(pos.tile));
                    sky.fallen += 1;
                    bout.clock = STARS_EVERY;
                } else if is_due {
                    next = Some((OPEN, LOWERS));
                }
            }
            AIMS => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due {
                    draw_beam(&mut commands, &art, *pos, bout.aim);
                    cues.write(Cue::PowerDies.at(pos.tile));
                    next = Some((SHINES, 0.3));
                }
            }
            SHINES => {
                boss.perform_as(Act::Attack, 0.1);
                let at = target(&people, pos.tile, bout.count);
                let at = at.filter(|at| ground.is_clear(pos.tile, *at));
                if !is_due {
                } else if let Some(at) = at.filter(|_| bout.phase > 0 && sky.fallen == 0) {
                    // Once more, at somebody else if there is one.
                    sky.fallen = 1;
                    boss.facing = (at - pos.tile).normalize_or(Vec2::Y);
                    bout.aim = aim_beam(&mut commands, &art, &ground, pos.tile, at, BEAM_AGAIN);
                    next = Some((AIMS, BEAM_AGAIN));
                } else {
                    next = Some((OPEN, LOWERS));
                }
            }
            WEAVES => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due && sky.fallen < WAVES {
                    let left = if sky.fallen == 0 { FIRST_WAVE } else { WAVE };
                    let gap = gap(sky.fallen, bout.count);
                    let star = |far| (left, far, WAVE_DAMAGE);
                    drop_star(&mut commands, &art, &ground, bout.aim, star(MIDDLE));
                    for index in (0..AROUND).filter(|index| *index != gap) {
                        let at = bout.aim + place_in_the_pattern(index);
                        drop_star(&mut commands, &art, &ground, at, star(STAR.1 - 0.1));
                    }
                    cues.write(Cue::Clicks.at(pos.tile));
                    sky.fallen += 1;
                    // Only when these have fallen does one see the next.
                    bout.clock = left;
                } else if is_due {
                    next = Some((OPEN, SPENT));
                }
            }
            _ => {
                if is_due {
                    next = Some((ROAMS, RESTS));
                }
            }
        }
        if let Some((step, clock)) = next {
            if step == OPEN {
                boss.stagger(clock);
            }
            (bout.step, bout.clock) = (step, clock);
        }
    }
}

/// Announces the beam, up to the next wall. Returns its whole way.
fn aim_beam(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    from: Vec2,
    at: Vec2,
    left: f32,
) -> Vec2 {
    let way = (at - from).normalize_or(Vec2::Y);
    let along = way * free_way(ground, from, way, BEAM.1);
    let blow = Omen {
        reach: Reach::Lane {
            along,
            half: BEAM_WIDE,
        },
        left,
        damage: BEAM.2,
        push: 5.0,
    };
    omen(commands, art, from, blow);
    along
}

fn draw_beam(commands: &mut Commands, art: &Art, from: Pos, along: Vec2) {
    const APART: f32 = 0.12;
    let count = (along.length() / APART) as u32;
    for index in 0..count {
        let share = index as f32 / count as f32;
        commands.spawn((
            speck(art, Color::srgb(2.2, 2.8, 3.4), 4.0),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: 0.22 + share * 0.06,
            },
            // It comes from its eye down to the height of a chest.
            Pos::at(
                from.tile + along * share,
                50.0 - 32.0 * (share * 3.0).min(1.0),
            ),
            Layer::NearSide,
            Nudge(1.0),
        ));
        if index % 16 == 0 {
            let at = Pos::at(from.tile + along * share, 10.0);
            flash(commands, at, STARLIGHT, 60.0, 1.6, 0.25);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gap_in_the_pattern_is_safe_and_can_be_reached_in_time() {
        let (far, slowest) = (STAR.1 - 0.1, 3.3);
        for count in 0..8 {
            let gap = |wave| place_in_the_pattern(gap(wave, count));
            for wave in 0..WAVES {
                let safe = gap(wave);
                assert!(safe.length() > MIDDLE + 0.5);
                for index in 0..AROUND {
                    let at = place_in_the_pattern(index);
                    assert!(
                        at == safe || at.distance(safe) > far + 0.5,
                        "{wave} {index}"
                    );
                }
                let from = if wave == 0 { Vec2::ZERO } else { gap(wave - 1) };
                let warned = if wave == 0 { FIRST_WAVE } else { WAVE };
                // The edge of the gap is enough.
                assert!(from.distance(safe) - 0.5 < warned * slowest, "{wave}");
            }
        }
    }
}
