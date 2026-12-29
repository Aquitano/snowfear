//! The big one of the observatory, with an instrument where its head was. It rises off the ground, goes round
//! people and marks where stars will fall: first where they are, then where they are going. Its rays go
//! round like the hand of a clock. Neither comes through a roof, but a ray comes through a door.
//!
//! A star does not ask whom it hits. Whoever keeps close to it gets it struck by its own. A gust spoils its
//! aim as well and opens its guard. From half its health on it calls down a whole pattern with one gap that
//! moves, and somebody comes with the wind.

use bevy::prelude::*;

use super::{
    Bout, Omen, Reach,
    change::{call, draw, surround},
    foundry::{WHILE_OPEN, free_way, targets},
    omen,
};
use crate::{
    art::{Art, creatures::Act},
    effects::{Effects, Particle, Say, flash, speck, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    player::Player,
    run::{Run, SEATS},
    sound::{Cue, CueAt},
    strangers::{Breed, LOSES_SIGHT, Stranger},
};

// The steps of its moves.
const ROAMS: u8 = 0;
const CALLS: u8 = 1;
const SHINES: u8 = 2;
const TURNS: u8 = 3;
const WEAVES: u8 = 4;
const OPEN: u8 = 5;
const BURSTS: u8 = 6;
const DARTS: u8 = 7;

/// Tiles per second, before and after it has changed.
const SPEED: [f32; 2] = [2.9, 3.5];
/// It wants to be this far away, in tiles, and goes round by so many radians, more if there is no room.
const KEEPS: f32 = 4.6;
const AHEAD: [f32; 5] = [0.7, 1.1, 1.6, 2.2, 2.9];
const RESTS: [f32; 2] = [0.9, 0.6];
/// How high it floats while it calls something down, in pixels.
const FLOATS: f32 = 7.0;
/// After so many moves it has to lower its arms.
const TIRES_AFTER: u32 = 4;
/// Seconds that it stands open then, after the pattern, and when a gust or a star hits it.
const LOWERS: f32 = 1.6;
const SPENT: f32 = 2.0;
const BLOWN: f32 = 2.0;
const STRUCK: f32 = 2.0;
/// The share of its health from which on it knows the pattern.
pub(super) const DESPERATE: f32 = 0.5;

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
const BEAM_WIDE: f32 = 0.42;
/// How many rays it aims, before and after, and seconds between two of them.
const RAYS: [u8; 2] = [2, 3];
const RAYS_EVERY: f32 = 0.7;
/// The hand of the clock: so many rays, seconds between them and the angle from one to the next.
const HAND: (u8, f32, f32) = (5, 0.36, 0.34);
/// Whoever comes this close is thrown back, and it is somewhere else.
const TOO_CLOSE: f32 = 2.7;
const BURST: (f32, f32, f32) = (0.8, 2.6, 16.0);
const DART: (f32, f32) = (0.32, 11.0);

/// How many gusts bring drifters.
const CALLS_FOR_HELP: u8 = 2;

/// The pattern: so many circles around one in the middle, in this many waves.
const AROUND: usize = 8;
const FAR: f32 = 2.6;
const MIDDLE: f32 = 1.45;
const WAVES: u8 = 4;
const FIRST_WAVE: f32 = 1.4;
const WAVE: f32 = 1.05;
const WAVE_DAMAGE: f32 = 14.0;

const STARLIGHT: Vec3 = Vec3::new(0.55, 0.75, 1.0);

/// A ray that has been announced.
struct Ray {
    from: Pos,
    along: Vec2,
    left: f32,
}

/// What it knows of the sky and of the people under it.
#[derive(Component, Default)]
pub struct Sky {
    was: [Vec2; SEATS],
    /// Tiles per second of everybody.
    drift: [Vec2; SEATS],
    /// Stars, rays or waves of this move so far.
    fallen: u8,
    is_blown: bool,
    last: u8,
    /// Goes the other way round.
    is_left: bool,
    /// Which way round the hand of the clock turns.
    hand: f32,
    /// How often it has called drifters.
    called: u8,
    /// Where stars are about to come down, and in how many seconds.
    stars: Vec<(Vec2, f32)>,
    rays: Vec<Ray>,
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
    stars: &mut Vec<(Vec2, f32)>,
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
    stars.push((at, left));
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

/// Round somebody at its distance, and through a hut to whoever is behind it. Says whether it gets on.
fn go_round(
    boss: &mut Stranger,
    pos: &mut Pos,
    ground: &Ground,
    is_left: &mut bool,
    at: Vec2,
    (speed, dt): (f32, f32),
) -> bool {
    let from = (pos.tile - at).normalize_or(Vec2::X);
    let side = if *is_left { -1.0 } else { 1.0 };
    // The next place round them where it can float, and from which it sees them if there is one.
    let is_free = |place: &Vec2| {
        let mut cells = Ground::body_cells(*place).into_iter();
        cells.all(|cell| ground.is_open(cell, false) && !ground.indoors.contains(&cell))
    };
    // Further out as well, or it hangs still while somebody stands in the middle of the dome.
    let goal = [KEEPS, KEEPS * 1.7].into_iter().find_map(|far| {
        let places = AHEAD.map(|turn| at + Vec2::from_angle(turn * side).rotate(from) * far);
        let mut free = places.into_iter().filter(is_free);
        let clear = free.clone().find(|place| ground.is_clear(*place, at));
        clear.or_else(|| free.next())
    });
    let Some(goal) = goal else {
        *is_left = !*is_left;
        return false;
    };
    let gone = boss.go_to(ground, pos, goal, speed, dt);
    if gone < speed * dt * 0.3 {
        *is_left = !*is_left;
    }
    boss.facing = (at - pos.tile).normalize_or(Vec2::Y);
    gone > 0.0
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
    let drifters = bosses
        .iter()
        .filter(|(_, it, ..)| it.breed == Breed::Drifter && it.health() > 0.0)
        .count();
    for (entity, mut boss, mut pos, mut bout, sky) in &mut bosses {
        if boss.breed != Breed::Stargazer || boss.health() <= 0.0 {
            continue;
        }
        let Some(mut sky) = sky else {
            commands.entity(entity).insert(Sky::default());
            continue;
        };
        let sky = &mut *sky;
        let people = targets(&mut run, players.iter());
        sky.watch(&people, dt);
        let prey = bout.target(&boss, &people, pos.tile, LOSES_SIGHT);
        if bout.phase == 0 && boss.health_share() < DESPERATE {
            bout.phase = 1;
            effects.jolt(8.0);
            cues.write(Cue::Roars.at(pos.tile));
            say.write(Say::new("The sky falls. Find the gap."));
            surround(
                &mut commands,
                &art,
                (entity, *pos),
                STARLIGHT,
                (8, 1.1, 34.0),
            );
        }
        let phase = usize::from(bout.phase);
        let is_in = |at: Vec2| ground.indoors.contains(&at.floor().as_ivec2());
        let is_blown = run.observatory_gust && !is_in(pos.tile);
        let is_open = bout.step == OPEN || is_blown;
        boss.set_boss_resistance(if is_open { WHILE_OPEN } else { 1.0 });
        bout.clock -= dt;
        let mut next = None;
        if is_blown && !std::mem::replace(&mut sky.is_blown, is_blown) {
            // Whatever it was about to do is off.
            next = Some((OPEN, BLOWN));
            if let Some(prey) =
                prey.filter(|_| bout.phase > 0 && drifters < 2 && sky.called < CALLS_FOR_HELP)
            {
                sky.called += 1;
                let who = (Breed::Drifter, prey);
                call(&mut commands, &art, &ground, &mut run, who);
            }
        }
        sky.is_blown = is_blown;
        let mut is_struck = false;
        sky.stars.retain_mut(|(at, left)| {
            *left -= dt;
            is_struck |= *left <= 0.0 && at.distance(pos.tile) < STAR.1 + 0.2;
            *left > 0.0
        });
        if is_struck && bout.step != OPEN {
            next = Some((OPEN, STRUCK));
            let light = Color::srgb(1.6, 2.2, 3.0);
            spray(&mut commands, &art, *pos, Layer::NearSide, light, 40);
            effects.jolt(6.0);
            cues.write(Cue::HitsIron.at(pos.tile));
        }
        sky.rays.retain_mut(|ray| {
            ray.left -= dt;
            if ray.left <= 0.0 {
                draw_beam(&mut commands, &art, ray.from, ray.along);
                cues.write(Cue::PowerDies.at(ray.from.tile));
            }
            ray.left > 0.0
        });
        let floats = match bout.step {
            OPEN => 0.0,
            ROAMS if phase == 0 => 0.0,
            _ => FLOATS,
        };
        pos.height += (floats - pos.height).clamp(-40.0 * dt, 14.0 * dt);
        let is_due = bout.clock <= 0.0;
        let tires = bout.count.is_multiple_of(TIRES_AFTER);
        let rests = match bout.step {
            WEAVES => (OPEN, SPENT),
            _ if tires => (OPEN, LOWERS),
            _ => (ROAMS, RESTS[phase]),
        };
        let is_everybody_in = people.iter().all(|(_, at)| is_in(*at));
        if !matches!(bout.step, OPEN | BURSTS | DARTS) && next.is_none() {
            let Some(at) = prey else {
                boss.perform_as(Act::Idle, 0.1);
                (bout.step, bout.clock) = (ROAMS, RESTS[phase]);
                continue;
            };
            let speed = SPEED[phase] * if bout.step == ROAMS { 1.0 } else { 0.75 };
            let left = &mut sky.is_left;
            let is_on = go_round(&mut boss, &mut pos, &ground, left, at, (speed, dt));
            let act = match bout.step {
                ROAMS if is_on && phase == 0 => Act::Walk,
                ROAMS => Act::Idle,
                _ => Act::Wind,
            };
            boss.perform_as(act, 0.1);
        }
        let prey = prey.unwrap_or(pos.tile);
        let is_clear = ground.is_clear(pos.tile, prey);
        match bout.step {
            _ if next.is_some() => {}
            ROAMS if is_due => {
                let is_near = |(_, at): &(usize, Vec2)| at.distance(pos.tile) < TOO_CLOSE;
                let moves = [
                    (CALLS, !is_everybody_in),
                    (SHINES, is_clear && !is_blown),
                    (TURNS, is_clear),
                    (WEAVES, bout.phase > 0 && !is_everybody_in),
                ];
                let kind = match people.iter().any(is_near) && sky.last != BURSTS {
                    true => Some(BURSTS),
                    false => draw(&mut run, &moves, sky.last),
                };
                let Some(kind) = kind else {
                    continue;
                };
                sky.last = kind;
                sky.fallen = 0;
                bout.count += 1;
                bout.aim = prey;
                next = Some((kind, 0.0));
                if kind == BURSTS {
                    let (left, far, damage) = BURST;
                    let blow = Omen {
                        reach: Reach::Circle(far),
                        left,
                        damage,
                        push: 9.0,
                    };
                    omen(&mut commands, &art, pos.tile, blow);
                    cues.write(Cue::Roars.at(pos.tile));
                    next = Some((BURSTS, left));
                } else if matches!(kind, SHINES | TURNS) {
                    bout.aim = (prey - pos.tile).normalize_or(Vec2::Y);
                    sky.hand = if sky.is_left { -1.0 } else { 1.0 };
                    cues.write(Cue::WheelTurns.at(pos.tile));
                }
            }
            CALLS if is_due && sky.fallen < STARS[phase] => {
                let foresees = sky.fallen % 2 == 1;
                for &(who, at) in &people {
                    let ahead = if foresees { sky.drift[who] } else { Vec2::ZERO };
                    let blown = if is_blown { BLOWS } else { Vec2::ZERO };
                    let at = ground.slide(at, ahead * FORESEES, false) + blown;
                    drop_star(&mut commands, &art, &ground, at, &mut sky.stars, STAR);
                }
                cues.write(Cue::Clicks.at(pos.tile));
                sky.fallen += 1;
                bout.clock = STARS_EVERY;
            }
            SHINES if is_due && sky.fallen < RAYS[phase] => {
                if is_clear {
                    let way = prey - pos.tile;
                    sky.rays
                        .push(aim_beam(&mut commands, &art, &ground, *pos, way));
                }
                sky.fallen += 1;
                bout.clock = RAYS_EVERY;
            }
            TURNS if is_due && sky.fallen < HAND.0 => {
                // From one side of them to the other.
                let turn = (f32::from(sky.fallen) - f32::from(HAND.0 / 2)) * HAND.2 * sky.hand;
                let way = Vec2::from_angle(turn).rotate(bout.aim);
                sky.rays
                    .push(aim_beam(&mut commands, &art, &ground, *pos, way));
                sky.fallen += 1;
                bout.clock = HAND.1;
            }
            WEAVES if is_due && sky.fallen < WAVES => {
                let left = if sky.fallen == 0 { FIRST_WAVE } else { WAVE };
                let gap = gap(sky.fallen, bout.count);
                let star = |far| (left, far, WAVE_DAMAGE);
                let stars = &mut sky.stars;
                drop_star(&mut commands, &art, &ground, bout.aim, stars, star(MIDDLE));
                for index in (0..AROUND).filter(|index| *index != gap) {
                    let at = bout.aim + place_in_the_pattern(index);
                    let star = star(STAR.1 - 0.1);
                    drop_star(&mut commands, &art, &ground, at, stars, star);
                }
                cues.write(Cue::Clicks.at(pos.tile));
                sky.fallen += 1;
                // Only when these have fallen does one see the next.
                bout.clock = left;
            }
            BURSTS => {
                boss.perform_as(Act::Wind, 0.1);
                if is_due {
                    let away = (pos.tile - prey).normalize_or(Vec2::Y);
                    let side = away.perp() * if sky.is_left { -0.7 } else { 0.7 };
                    bout.aim = (away + side).normalize();
                    cues.write(Cue::Dashes.at(pos.tile));
                    next = Some((DARTS, DART.0));
                }
            }
            DARTS => {
                boss.perform_as(Act::Rush, 0.1);
                boss.slip(&ground, &mut pos, bout.aim * DART.1 * dt);
                let trail = (
                    speck(&art, Color::srgb(1.4, 2.0, 2.8), 4.0),
                    lasts(0.4),
                    Pos::at(pos.tile, 24.0),
                );
                commands.spawn((trail, Layer::NearSide, Nudge(-0.2)));
                if is_due {
                    next = Some(rests);
                }
            }
            _ if is_due && bout.step != ROAMS => {
                next = Some(match bout.step {
                    OPEN => (ROAMS, RESTS[phase]),
                    _ => rests,
                });
            }
            _ => {}
        }
        if let Some((step, clock)) = next {
            if step == OPEN {
                boss.stagger(clock);
            }
            (bout.step, bout.clock) = (step, clock);
        }
    }
}

fn lasts(left: f32) -> Particle {
    Particle {
        drift: Vec2::ZERO,
        rise: 0.0,
        gravity: 0.0,
        left,
    }
}

/// Announces a ray, up to the next wall.
fn aim_beam(commands: &mut Commands, art: &Art, ground: &Ground, from: Pos, way: Vec2) -> Ray {
    let (left, far, _) = BEAM;
    let way = way.normalize_or(Vec2::Y);
    let along = way * free_way(ground, from.tile, way, far);
    let blow = Omen {
        reach: Reach::Lane {
            along,
            half: BEAM_WIDE,
        },
        left,
        damage: BEAM.2,
        push: 5.0,
    };
    omen(commands, art, from.tile, blow);
    Ray { from, along, left }
}

fn draw_beam(commands: &mut Commands, art: &Art, from: Pos, along: Vec2) {
    const APART: f32 = 0.12;
    let count = (along.length() / APART) as u32;
    for index in 0..count {
        let share = index as f32 / count as f32;
        commands.spawn((
            speck(art, Color::srgb(2.2, 2.8, 3.4), 4.0),
            lasts(0.22 + share * 0.06),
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
