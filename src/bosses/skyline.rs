//! The big one of the city. The last tenant of the tower has kept its lights, and throws them.
//!
//! It walks its rounds, looks for somebody with its searchlight and fires where the light has held them.
//! Whoever gets out of the light leaves it standing there blind. It leaps over walls as well. Then the glass
//! of the tower comes down, and what lies there crunches. In the end the power fails: it runs through the
//! dark, goes by its ears, and one goes by one's own. Others have ears too. But it does not see its own
//! glass either, and slips on it.

use bevy::{math::ops, prelude::*};

use super::{
    Bout, Omen, Reach,
    change::{Orbits, call, draw, surround},
    omen,
};
use crate::{
    arms::Gun,
    art::{Art, creatures::Act},
    effects::{Banner, Effects, Particle, Say, chunks, flash, speck},
    ground::Ground,
    iso::{Layer, Nudge, Pos, by_place},
    lamps::Soft,
    player::Player,
    run::Run,
    sound::{Cue, CueAt},
    stops::AtStop,
    strangers::{Breed, Stranger},
    view::Glow,
};

pub(super) const GLASS_BELOW: f32 = 0.6;
pub(super) const DARK_BELOW: f32 = 0.3;
/// It notices nobody who is farther away, until they shoot.
const NOTICES: f32 = 12.0;

const WALKS: f32 = 3.6;
/// The distance it likes, in tiles.
const NEAREST: f32 = 5.0;
const FARTHEST: f32 = 7.5;
/// Seconds between two moves, and how fast it walks while it looks for somebody or throws.
const MOVES_FOR: f32 = 0.8;
const STROLLS: f32 = 2.4;
/// After so many moves it has to get its breath back.
const TIRES_AFTER: u32 = 5;
/// Seconds that it is open: not at all after most moves, but tired, when it has lost somebody out of its light, after a
/// lunge, and when it has slipped on glass.
const PAUSES: f32 = 0.0;
const TIRED: f32 = 1.7;
const BLINDED: f32 = 2.3;
const PANTS: f32 = 0.5;
const SLIPPED: f32 = 2.2;

/// The light on the ground: how wide it is, how fast it comes and how fast it follows. One walks a little
/// faster than it follows, but out of its middle only a dash is quick enough.
const BEAM: f32 = 1.5;
const BEAM_COMES: f32 = 8.0;
const BEAM_FOLLOWS: f32 = 2.9;
/// Seconds in the light until it fires, out of it until it has lost its aim, and of the whole search.
const LOCKS_AFTER: f32 = 0.95;
const LOSES_AFTER: f32 = 0.9;
const SEARCHES: f32 = 6.0;
const LANE: f32 = 13.0;
const LANE_WARNS: f32 = 0.7;

const LAMPS: u8 = 3;
const LAMP_EVERY: f32 = 0.55;
const LAMP_WARNS: f32 = 0.85;

const PANES: usize = 6;
const PANE: f32 = 1.25;
const PANE_WARNS: f32 = 0.95;
/// They come down in so many beats, so that it does not flicker.
const PANE_EVERY: f32 = 0.36;
const PANE_BEATS: usize = 4;
/// More heaps than this would leave no quiet ground.
const MOST_SHARDS: usize = 12;

const SHOVES_WITHIN: f32 = 3.2;
const SHOVES: f32 = 3.2;
const SHOVE_WARNS: f32 = 0.85;

/// Seconds until it lands, tiles and damage, how long of that it flies, and how high in pixels.
const LEAP: (f32, f32, f32) = (1.05, 2.1, 20.0);
const FLIES_FOR: f32 = 0.7;
const HIGHEST: f32 = 52.0;

const SLIPS: f32 = 6.5;
const SLIPS_FOR: f32 = 1.2;
const LUNGE_WARNS: f32 = 0.7;
const LUNGES: f32 = 28.0;
const FARTHEST_LUNGE: f32 = 8.0;
const DRAWS_BACK: f32 = 0.8;

const LIGHT: Vec3 = Vec3::new(1.0, 0.86, 0.55);
const GLASS: Color = Color::srgb(0.75, 0.95, 1.1);

// What `Bout::step` means.
const CHOOSES: u8 = 0;
const SEARCHING: u8 = 1;
const FIRING: u8 = 2;
const THROWING: u8 = 3;
const RAINING: u8 = 4;
const SHOVING: u8 = 5;
const ACTS: u8 = 6;
const OPEN: u8 = 7;
const SLIPPING: u8 = 8;
const LUNGING: u8 = 9;
const SLIDING: u8 = 10;
const LEAPING: u8 = 11;

/// What it has to keep in mind besides its `Bout`.
#[derive(Component, Default)]
pub struct Lights {
    /// The seat of the one it is after.
    prey: usize,
    /// Seconds they have been in the light, and out of it since then.
    lit: f32,
    lost: f32,
    has_found: bool,
    /// Lamps or lunges that are still to come.
    more: u8,
    /// How long it is open after this move.
    opens: f32,
    beam: Option<Entity>,
    /// Seconds until the next sparks or steps.
    next_sign: f32,
    /// Where it has heard them last.
    heard: Vec2,
    /// The move before this one, and where a leap began.
    last: u8,
    from: Vec2,
}

/// The light on the ground.
#[derive(Component)]
pub struct Beam;

/// A pane on its way down.
#[derive(Component)]
pub struct Pane;

/// Whatever ends when the tenant falls.
#[derive(Component)]
pub struct OfTheTenant;

/// Lies there and crunches. Seconds until it does so again.
#[derive(Component)]
pub struct Shards(f32);

impl Shards {
    const REACH: f32 = 1.0;
    const EVERY: f32 = 0.5;
}

/// One splinter of the heap at this place.
#[derive(Component)]
pub struct Splinter(Vec2);

/// For what lies there and for what flies.
fn dot(commands: &mut Commands, art: &Art, at: Pos, color: Color, size: f32) -> Entity {
    let looks = (speck(art, color, size), Layer::NearSide, Nudge(-0.4));
    commands.spawn((looks, at, AtStop)).id()
}

fn lasts(seconds: f32, drift: Vec2) -> Particle {
    Particle {
        drift,
        rise: 0.0,
        gravity: 0.0,
        left: seconds,
    }
}

pub(super) fn fight(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    mut bosses: Query<
        (
            Entity,
            &mut Stranger,
            &mut Pos,
            &mut Bout,
            Option<&mut Lights>,
        ),
        Without<Player>,
    >,
    panes: Query<(&Omen, &Pos), (With<Pane>, Without<Stranger>, Without<Player>)>,
    mut shards: Query<(&mut Shards, &Pos), (Without<Stranger>, Without<Player>)>,
    mut beams: Query<
        &mut Pos,
        (
            With<Beam>,
            Without<Pane>,
            Without<Shards>,
            Without<Stranger>,
            Without<Player>,
        ),
    >,
    all_of_it: Query<Entity, With<OfTheTenant>>,
    (splinters, heaps_there, lights_around): (
        Query<(Entity, &Splinter)>,
        Query<(Entity, &Pos), (With<Shards>, Without<Stranger>, Without<Player>)>,
        Query<Entity, With<Orbits>>,
    ),
) {
    let dt = time.delta_secs().min(0.05);
    let tenant = bosses
        .iter_mut()
        .find(|(_, other, ..)| other.breed == Breed::Tenant && other.can_be_hurt());
    let Some((entity, mut boss, mut at, mut bout, lights)) = tenant.filter(|_| run.is_docked())
    else {
        for entity in &all_of_it {
            commands.entity(entity).despawn();
        }
        return;
    };
    let Some(mut lights) = lights else {
        commands.entity(entity).insert(Lights::default());
        boss.play(0.2, Act::Idle);
        return;
    };

    // Everybody whom it could get, in the order of their seats.
    let mut people: Vec<(usize, Vec2, bool)> = players
        .iter()
        .filter(|(player, _)| !player.aboard && player.leap.is_none())
        .filter(|(player, _)| {
            let person = run.person(player.who);
            person.is_some_and(|it| it.fallen.is_none())
        })
        .map(|(player, at)| (player.who, at.tile, player.stride > 0.0))
        .collect();
    people.sort_by_key(|(who, ..)| *who);

    // What has come down stays there.
    let mut fallen: Vec<Pos> = panes
        .iter()
        .filter(|(pane, _)| pane.left <= time.delta_secs())
        .map(|(_, at)| *at)
        .collect();
    fallen.sort_by(by_place);
    let mut heaps = shards.iter().count();
    for there in fallen {
        cues.write(Cue::GlassBreaks.at(there.tile));
        chunks(&mut commands, &art, there, Layer::NearSide, GLASS, 9);
        if heaps < MOST_SHARDS {
            heaps += 1;
            commands.spawn((crate::InRun, AtStop, Shards(0.0), there));
            for index in 0..11 {
                let away = 0.25 + (index % 4) as f32 * 0.22;
                let aside = Vec2::from_angle(index as f32 * 2.4) * away;
                let size = 2.0 + (index % 3) as f32;
                let shade = 0.55 + (index % 3) as f32 * 0.2;
                let color = LinearRgba::from(GLASS) * shade;
                let color = color.with_alpha(1.0).into();
                let at = Pos::at(there.tile + aside, 0.5);
                let splinter = dot(&mut commands, &art, at, color, size);
                commands.entity(splinter).insert(Splinter(there.tile));
            }
        }
    }
    for (mut heap, there) in &mut shards {
        heap.0 = (heap.0 - dt).max(0.0);
        let mut steps_on_it = people
            .iter()
            .filter(|(_, it, moves)| *moves && it.distance(there.tile) < Shards::REACH);
        if heap.0 == 0.0
            && let Some((who, ..)) = steps_on_it.next()
        {
            heap.0 = Shards::EVERY;
            let heard = &mut run.visitors.heard[*who];
            *heard = heard.max(1.0);
            cues.write(Cue::ScrapesGlass.at(there.tile));
        }
    }

    let is_struck = boss.is_struck_now();
    let is_near = |(_, it, _): &(usize, Vec2, bool)| it.distance(at.tile) < NOTICES;
    let has_begun = bout.phase > 0;
    if people.is_empty() || !has_begun && !is_struck && !people.iter().any(is_near) {
        if let Some(beam) = lights.beam.take() {
            commands.entity(beam).try_despawn();
        }
        boss.hide(false);
        boss.play(0.2, Act::Idle);
        if bout.step == LEAPING {
            // Not on top of the wall it was leaping over.
            at.tile = bout.aim;
        }
        at.height = 0.0;
        (bout.step, bout.clock) = (CHOOSES, MOVES_FOR);
        return;
    }
    let phase = match boss.health_share() {
        share if share < DARK_BELOW => 3,
        share if share < GLASS_BELOW => 2,
        _ => 1,
    };
    let Some(&(who, prey, _)) = people
        .iter()
        .find(|(who, ..)| *who == lights.prey)
        .or(people.first())
    else {
        return;
    };
    lights.prey = who;
    let is_loud = run.visitors.heard[who] > 0.0 || run.is_heard_walking(who);
    if is_loud || !has_begun {
        lights.heard = prey;
    }

    bout.clock -= dt;
    lights.next_sign -= dt;
    let is_over = bout.clock <= 0.0;
    let shows_a_sign = lights.next_sign <= 0.0;
    let towards = (prey - at.tile).normalize_or(boss.facing);
    let mut act = Act::Idle;
    let mut next = None;
    // What it does on its feet, it does on its rounds.
    let walks = match bout.step {
        CHOOSES if !is_over && bout.phase < 3 => WALKS,
        SEARCHING | THROWING | RAINING => STROLLS,
        _ => 0.0,
    };
    if walks > 0.0 {
        let far = prey.distance(at.tile);
        let side = towards.perp()
            * if bout.count.is_multiple_of(2) {
                2.0
            } else {
                -2.0
            };
        let to = match far {
            far if far > FARTHEST || !ground.is_clear(at.tile, prey) => prey,
            far if far < NEAREST => at.tile - towards * 1.2 + side,
            _ => at.tile + side,
        };
        let gone = boss.go_to(&ground, &mut at, to, walks, dt);
        act = if gone > 0.0 { Act::Walk } else { Act::Idle };
        boss.facing = towards;
    }
    let rests = match bout.count.is_multiple_of(TIRES_AFTER) {
        true => TIRED,
        false => PAUSES,
    };
    match bout.step {
        CHOOSES if !is_over && bout.phase < 3 => {}
        CHOOSES => {
            // The next move is for the next one of them.
            let turn = people.iter().position(|(it, ..)| *it == who).unwrap_or(0);
            let (who, prey, _) = people[(turn + 1) % people.len()];
            (lights.prey, lights.lit, lights.lost) = (who, 0.0, 0.0);
            lights.has_found = false;
            let is_new = phase > bout.phase;
            bout.phase = bout.phase.max(phase);
            bout.count = if is_new { 0 } else { bout.count + 1 };
            if is_new && phase == 2 {
                cues.write(Cue::Roars.at(at.tile));
                say.write(Say::new("Glass is falling. Watch the ground."));
                effects.jolt(5.0);
                let glass = Vec3::new(0.6, 0.9, 1.0);
                surround(&mut commands, &art, (entity, *at), glass, (8, 1.0, 24.0));
            } else if is_new && phase == 3 {
                cues.write(Cue::PowerDies.at(at.tile));
                banner.warn("The power fails", "It hears you now. Listen.");
                effects.jolt(8.0);
                for light in &lights_around {
                    commands.entity(light).despawn();
                }
                let who = (Breed::Listener, prey);
                call(&mut commands, &art, &ground, &mut run, who);
            }
            let is_hugged = people
                .iter()
                .any(|(_, it, _)| it.distance(at.tile) < SHOVES_WITHIN);
            let is_dark = bout.phase == 3;
            let moves = [
                (SEARCHING, !is_dark && ground.is_clear(at.tile, prey)),
                (THROWING, !is_dark),
                (LEAPING, bout.count > 1),
                (RAINING, bout.phase > 1),
                (SLIPPING, is_dark),
            ];
            let kind = match is_new {
                // One sees at once what has changed.
                true if phase == 2 => RAINING,
                true if phase == 3 => SLIPPING,
                // Whoever stands at its feet is not in any light.
                _ if is_hugged && !is_dark && lights.last != SHOVING => SHOVING,
                _ => draw(&mut run, &moves, lights.last).unwrap_or(SLIPPING),
            };
            lights.last = kind;
            lights.opens = rests;
            let blow = |far, left, damage, push| Omen {
                reach: Reach::Circle(far),
                left,
                damage,
                push,
            };
            next = Some(match kind {
                SLIPPING => {
                    // Every second time it comes twice.
                    lights.more = (bout.count % 2) as u8;
                    lights.heard = prey;
                    let turn = 1.2 + run.rng.f32() * 2.4;
                    let from = (at.tile - prey).normalize_or(Vec2::X);
                    let beside = Vec2::from_angle(turn).rotate(from);
                    bout.aim = ground.slide(prey, beside * 4.5, false);
                    (SLIPPING, SLIPS_FOR)
                }
                SHOVING => {
                    let blow = blow(SHOVES, SHOVE_WARNS, 14.0, 10.0);
                    let blow = omen(&mut commands, &art, at.tile, blow);
                    commands.entity(blow).insert(OfTheTenant);
                    cues.write(Cue::Roars.at(at.tile));
                    (SHOVING, SHOVE_WARNS)
                }
                RAINING => {
                    let_it_rain(&mut commands, &art, &ground, &mut run, prey, people.len());
                    cues.write(Cue::FrameRattles.at(at.tile));
                    let last = (PANE_BEATS - 1) as f32;
                    (RAINING, PANE_WARNS + last * PANE_EVERY)
                }
                THROWING => {
                    lights.more = LAMPS + u8::from(phase == 2);
                    (THROWING, 0.35)
                }
                LEAPING => {
                    lights.from = at.tile;
                    bout.aim = prey;
                    let blow = blow(LEAP.1, LEAP.0, LEAP.2, 8.0);
                    let blow = omen(&mut commands, &art, prey, blow);
                    commands.entity(blow).insert(OfTheTenant);
                    cues.write(Cue::Leaps.at(at.tile));
                    boss.facing = towards;
                    (LEAPING, LEAP.0)
                }
                _ => {
                    bout.aim = at.tile + towards * 1.5;
                    cues.write(Cue::LampsCatch.at(at.tile));
                    let beam = commands.spawn((
                        crate::InRun,
                        AtStop,
                        OfTheTenant,
                        Beam,
                        Soft,
                        Visibility::default(),
                        Pos::at(bout.aim, 0.0),
                        Glow::new(LIGHT, 74.0, 2.6).lifted(4.0),
                    ));
                    lights.beam = Some(beam.id());
                    (SEARCHING, SEARCHES)
                }
            });
        }
        SEARCHING => {
            // Glass under somebody's feet turns it to them at once.
            let speed = match lights.has_found {
                true if run.visitors.heard[who] == 1.0 => BEAM_FOLLOWS * 2.0,
                true => BEAM_FOLLOWS,
                false => BEAM_COMES,
            };
            let way = prey - bout.aim;
            bout.aim += way.clamp_length_max(speed * dt);
            if let Some(mut light) = lights.beam.and_then(|it| beams.get_mut(it).ok()) {
                light.tile = bout.aim;
            }
            // Behind a wall it is dark.
            let is_lit = prey.distance(bout.aim) < BEAM && ground.is_clear(at.tile, prey);
            if is_lit {
                lights.has_found = true;
                lights.lit += dt;
                lights.lost = 0.0;
            } else if lights.has_found {
                lights.lost += dt;
                lights.lit = (lights.lit - dt).max(0.0);
            }
            if shows_a_sign {
                lights.next_sign = 0.09;
                // The closer it is to firing, the redder it gets.
                let hot = (lights.lit / LOCKS_AFTER).min(1.0);
                let color = Color::srgb(2.0, 1.7 - 1.3 * hot, 1.0 - 0.8 * hot);
                for index in 0..14 {
                    let turn = index as f32 / 14.0 * std::f32::consts::TAU;
                    let edge = bout.aim + Vec2::from_angle(turn) * BEAM;
                    let edge = dot(&mut commands, &art, Pos::at(edge, 1.0), color, 2.0);
                    commands.entity(edge).insert(lasts(0.1, Vec2::ZERO));
                }
                for index in 1..8 {
                    let share = index as f32 / 8.0;
                    let high = 66.0 * (1.0 - share);
                    let on_the_way = Pos::at(at.tile.lerp(bout.aim, share), high);
                    let spark = dot(&mut commands, &art, on_the_way, color, 1.0);
                    commands.entity(spark).insert(lasts(0.1, Vec2::ZERO));
                }
            }
            if lights.lit > LOCKS_AFTER {
                let to = at.tile + towards * LANE;
                let to = ground.wall_between(at.tile, to).unwrap_or(to);
                let blow = Omen {
                    reach: Reach::Lane {
                        along: to - at.tile,
                        half: 0.75,
                    },
                    left: LANE_WARNS,
                    damage: 18.0,
                    push: 6.0,
                };
                let blow = omen(&mut commands, &art, at.tile, blow);
                commands.entity(blow).insert(OfTheTenant);
                bout.aim = to;
                cues.write(Cue::Loads.at(at.tile));
                next = Some((FIRING, LANE_WARNS));
            } else if lights.lost > LOSES_AFTER || is_over {
                // It has lost them, and stands there blinded by its own lamp.
                cues.write(Cue::Clicks.at(at.tile));
                lights.opens = BLINDED;
                next = Some((ACTS, 0.0));
            }
            if next.is_some()
                && let Some(beam) = lights.beam.take()
            {
                commands.entity(beam).try_despawn();
            }
        }
        FIRING => {
            // The lane is where it is, so it does not turn any more.
            act = Act::Wind;
            if is_over {
                cues.write(Cue::Shot(Gun::Longarm).at(at.tile));
                let way = bout.aim - at.tile;
                for index in 1..=10 {
                    let there = Pos::at(at.tile + way * (index as f32 / 10.0), 10.0);
                    flash(&mut commands, there, LIGHT, 46.0, 2.4, 0.18);
                }
                next = Some((ACTS, 0.25));
            }
        }
        THROWING => {
            if bout.clock > LAMP_EVERY - 0.2 && lights.more < LAMPS {
                act = Act::Attack;
            }
            if is_over {
                lights.more -= 1;
                let blow = Omen {
                    reach: Reach::Circle(1.35),
                    left: LAMP_WARNS,
                    damage: 14.0,
                    push: 5.0,
                };
                let blow = omen(&mut commands, &art, prey, blow);
                commands.entity(blow).insert(OfTheTenant);
                let color = Color::srgb(2.4, 1.8, 0.8);
                let lamp = dot(&mut commands, &art, Pos::at(at.tile, 44.0), color, 5.0);
                let drift = (prey - at.tile) / LAMP_WARNS;
                let flies = Particle {
                    // Up a little, and down on them.
                    rise: 30.0,
                    gravity: 2.0 * (44.0 + 30.0 * LAMP_WARNS) / (LAMP_WARNS * LAMP_WARNS),
                    ..lasts(LAMP_WARNS, drift)
                };
                let shines = Glow::new(LIGHT, 40.0, 1.6);
                commands.entity(lamp).insert((flies, Soft, shines));
                cues.write(Cue::Swing.at(at.tile));
                next = Some(match lights.more {
                    0 => (ACTS, 0.25),
                    _ => (THROWING, LAMP_EVERY),
                });
            }
        }
        RAINING if is_over => next = Some((ACTS, 0.0)),
        RAINING => {}
        SHOVING => {
            act = Act::Wind;
            if is_over {
                next = Some((ACTS, 0.25));
            }
        }
        LEAPING => {
            act = Act::Wind;
            let share = 1.0 - bout.clock / FLIES_FOR;
            if share > 0.0 {
                act = Act::Leap;
                let share = share.min(1.0);
                at.tile = lights.from.lerp(bout.aim, share);
                at.height = ops::sin(share * std::f32::consts::PI) * HIGHEST;
            }
            if is_over {
                at.height = 0.0;
                effects.jolt(6.0);
                cues.write(Cue::Lands.at(at.tile));
                next = Some((ACTS, 0.2));
            }
        }
        ACTS => {
            act = Act::Attack;
            if is_over {
                boss.hide(false);
                next = Some(match lights.opens {
                    0.0 => (CHOOSES, MOVES_FOR),
                    opens => (OPEN, opens),
                });
            }
        }
        OPEN => {
            if is_over {
                next = Some((CHOOSES, if bout.phase == 3 { 0.0 } else { MOVES_FOR }));
            }
        }
        SLIPPING => {
            act = Act::Rush;
            boss.hide(true);
            let to = bout.aim;
            boss.go_to(&ground, &mut at, to, SLIPS, dt);
            if shows_a_sign {
                // One hears it run, and sees a spark under its feet.
                lights.next_sign = 0.26;
                cues.write(Cue::Lands.at(at.tile));
                let color = Color::srgb(1.4, 1.1, 0.5);
                for index in 0..3 {
                    let aside = Vec2::from_angle(index as f32 * 2.1);
                    let spark = dot(&mut commands, &art, Pos::at(at.tile, 2.0), color, 2.0);
                    commands.entity(spark).insert(lasts(0.35, aside * 0.8));
                }
            }
            if is_over || at.tile.distance(to) < 0.3 {
                next = Some(gets_ready(
                    &mut commands,
                    &art,
                    &ground,
                    &mut cues,
                    *at,
                    &mut bout,
                    &lights,
                ));
                boss.hide(false);
                boss.facing = (bout.aim - at.tile).normalize_or(boss.facing);
            }
        }
        LUNGING => {
            act = Act::Wind;
            // It draws back before it comes.
            let back = (at.tile - bout.aim).normalize_or_zero();
            at.tile = ground.slide(at.tile, back * DRAWS_BACK * dt, false);
            if is_over {
                cues.write(Cue::Leaps.at(at.tile));
                let seconds = bout.aim.distance(at.tile) / LUNGES;
                next = Some((SLIDING, seconds));
            }
        }
        _ => {
            act = Act::Rush;
            let way = (bout.aim - at.tile).clamp_length_max(LUNGES * dt);
            at.tile = ground.slide(at.tile, way, false);
            let is_on = |there: &Pos| there.tile.distance(at.tile) < Shards::REACH;
            let glass = heaps_there.iter().filter(|(_, there)| is_on(there));
            if let Some((heap, there)) = glass.min_by(|a, b| by_place(a.1, b.1)) {
                // It takes the glass with it.
                chunks(&mut commands, &art, *there, Layer::NearSide, GLASS, 16);
                commands.entity(heap).despawn();
                for (splinter, _) in splinters.iter().filter(|(_, it)| it.0 == there.tile) {
                    commands.entity(splinter).despawn();
                }
                effects.jolt(7.0);
                cues.write(Cue::GlassBreaks.at(at.tile));
                boss.hide(false);
                next = Some((OPEN, SLIPPED));
            } else if is_over {
                effects.jolt(5.0);
                cues.write(Cue::Lands.at(at.tile));
                next = Some(if lights.more > 0 {
                    lights.more -= 1;
                    let ready = gets_ready(
                        &mut commands,
                        &art,
                        &ground,
                        &mut cues,
                        *at,
                        &mut bout,
                        &lights,
                    );
                    boss.facing = (bout.aim - at.tile).normalize_or(boss.facing);
                    ready
                } else {
                    lights.opens = PANTS;
                    (ACTS, 0.2)
                });
            }
        }
    }
    if let Some((step, seconds)) = next {
        (bout.step, bout.clock) = (step, seconds);
        lights.next_sign = 0.0;
        if step == OPEN {
            // A little longer, so that the ordinary hunt never comes in between.
            boss.stagger(seconds + 0.2);
        }
    }
    if bout.step != OPEN {
        boss.play(0.2, act);
    }
}

/// It stands in the dark and its lamp goes on. It comes down that lane to where it has heard somebody.
fn gets_ready(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    cues: &mut MessageWriter<CueAt>,
    at: Pos,
    bout: &mut Bout,
    lights: &Lights,
) -> (u8, f32) {
    let way = lights.heard - at.tile;
    let far = (way.length() + 2.0).min(FARTHEST_LUNGE);
    let to = at.tile + way.normalize_or(Vec2::Y) * far;
    bout.aim = ground.wall_between(at.tile, to).unwrap_or(to);
    let blow = Omen {
        reach: Reach::Lane {
            along: bout.aim - at.tile,
            half: 0.9,
        },
        left: LUNGE_WARNS,
        damage: 20.0,
        push: 8.0,
    };
    let blow = omen(commands, art, at.tile, blow);
    commands.entity(blow).insert(OfTheTenant);
    flash(commands, at, LIGHT, 90.0, 3.0, LUNGE_WARNS);
    cues.write(Cue::Roars.at(at.tile));
    (LUNGING, LUNGE_WARNS)
}

/// One pane where somebody stands, and the others around it. No two of them meet, so there is always
/// ground between them.
fn let_it_rain(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    run: &mut Run,
    prey: Vec2,
    people: usize,
) {
    let mut places = vec![prey];
    let wanted = PANES + 2 * (people - 1);
    for _ in 0..wanted * 6 {
        let turn = Vec2::from_angle(run.rng.f32() * std::f32::consts::TAU);
        let place = prey + turn * (2.8 + run.rng.f32() * 3.4);
        let is_apart = places
            .iter()
            .all(|it| it.distance(place) > PANE * 2.0 + 0.5);
        if places.len() < wanted && is_apart && ground.is_open(place.floor().as_ivec2(), false) {
            places.push(place);
        }
    }
    let count = places.len();
    for (index, place) in places.into_iter().enumerate() {
        let left = PANE_WARNS + (index * PANE_BEATS / count) as f32 * PANE_EVERY;
        let blow = Omen {
            reach: Reach::Circle(PANE),
            left,
            damage: 15.0,
            push: 3.0,
        };
        let blow = omen(commands, art, place, blow);
        commands.entity(blow).insert((OfTheTenant, Pane));
        let high = 160.0;
        let pane = dot(commands, art, Pos::at(place, high), GLASS, 5.0);
        let falls = Particle {
            gravity: 2.0 * high / (left * left),
            ..lasts(left, Vec2::ZERO)
        };
        commands.entity(pane).insert(falls);
    }
}
