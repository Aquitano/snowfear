//! The big one that was kept in a tank. When it has lost enough it wants back into one, and heals there
//! until somebody breaks the glass, or it does so itself by running into it. What runs out is so cold that
//! it slows it, and nobody else should stand in it either.
//!
//! It lunges, strikes around itself, and spits what it was kept in after whoever stays away. Where that
//! lands it is as cold, so whoever leads it through its own puddles gets away from it. Then two small ones
//! split off it and do everything after it, half a second late. In the end it has no patience for tanks, and
//! gets out of breath after each chain of moves.

use bevy::{
    ecs::schedule::ScheduleConfigs, ecs::system::ScheduleSystem, math::ops, prelude::*,
    sprite::Anchor,
};

use super::{
    Bout, Omen, Reach,
    change::{draw, surround},
    omen,
};
use crate::{
    arms::{SWING_SECONDS, swing_reaches},
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        institute::{Piece, Vat},
    },
    effects::{Cloud, Effects, Particle, Say, chunks, ring, speck, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos, by_place},
    lamps::Soft,
    loot::Chance,
    player::{Player, direction_index},
    run::{Run, Toll},
    sound::{Cue, CueAt},
    stops::AtStop,
    strangers::{BROTH, Breed, Stranger},
    view::Glow,
};

/// The shares of its health at which it splits, and at which it has no patience for tanks any more.
pub(super) const PHASES: [f32; 2] = [0.6, 0.3];
/// How close somebody comes until it notices them, in tiles.
const NOTICES: f32 = 8.5;
/// Seconds of warning before a lunge, by phase, and before it strikes around itself.
const LUNGE_WARNS: [f32; 3] = [0.8, 0.72, 0.62];
const SWEEP_WARNS: f32 = 0.85;
/// The last moment of the warning, in which it is on its way already.
const JUMPS_BEFORE: f32 = 0.1;
const LUNGE_SECONDS: f32 = 0.2;
const DRAWS_BACK: f32 = 0.9;
const LUNGES_FROM: f32 = 6.5;
const LUNGES_PAST: f32 = 1.6;
const LUNGE_HALF: f32 = 0.7;
/// Whoever stands right in front of it is under its arms.
const SWEEP: Reach = Reach::Ring(1.15, 3.1);
/// From this close it strikes around itself, and farther away than the second it can spit.
const SWEEPS_FROM: f32 = 3.0;
const SPITS_FROM: f32 = 2.2;
/// Somebody this close is noticed even if they lean on a tank, whose tiles count as cover.
const FEELS: f32 = 2.2;
/// Seconds until it lands, tiles and damage, seconds between two, and how many of them, by phase.
const SPIT: (f32, f32, f32) = (0.95, 1.25, 14.0);
const SPITS_EVERY: f32 = 0.42;
const SPITS_FROM_THE_TANK: f32 = 1.1;
const SPITS: [u32; 3] = [3, 3, 4];
/// How far ahead of somebody the second one of them goes, in tiles.
const AHEAD: f32 = 1.9;
const PUDDLE_LASTS: f32 = 6.0;
/// Tiles per second, and seconds between two moves.
const WALKS: [f32; 3] = [2.7, 3.0, 3.6];
const WAITS: [f32; 3] = [0.9, 0.8, 0.45];
/// After so many moves it is out of breath in the end.
const CHAIN: u32 = 4;
/// Seconds in which it does nothing. These are the chances to hurt it.
const OUT_OF_BREATH: f32 = 1.8;
const IN_THE_GLASS: f32 = 2.0;
const TORN_OUT: f32 = 2.2;
/// At these shares of its health it wants into a tank, and what it gets back there each second.
const WANTS_A_TANK: [f32; 3] = [0.8, 0.62, 0.45];
const HEALS: f32 = 0.03;
const HEALS_FOR: f32 = 4.0;
/// What a tank takes until it breaks, and how thick it is in tiles.
const GLASS: f32 = 20.0;
const TANK: f32 = 1.1;
/// From the middle of a tank to where it climbs in.
const BESIDE: f32 = 2.4;
const GAS_LASTS: f32 = 12.0;
const GAS_REACHES: f32 = 3.1;
/// Warmth that the gas takes each second.
const GAS_TAKES: f32 = 4.0;
/// What is left of its speed in it.
const SLOWED: f32 = 0.45;
const LATE_BY: f32 = 0.5;
const COPY_WARNS: f32 = 0.65;

// What `Bout::step` says.
const STALKS: u8 = 0;
const GATHERS: u8 = 1;
const LUNGES: u8 = 2;
const SWEEPS: u8 = 3;
const RESTS: u8 = 4;
const FLEES: u8 = 5;
const HEALS_UP: u8 = 6;
const SPITTING: u8 = 7;

/// Full until it has taken enough.
#[derive(Component)]
pub struct Tank {
    left: f32,
}

/// What makes one of the glass that stands at a `t` of the map.
pub fn tank() -> impl Bundle {
    let light = Glow::new(BROTH, 92.0, 0.8).flickers(0.06).lifted(30.0);
    (Tank { left: GLASS }, Soft, light)
}

/// Something has hit a wall there, and that may have been glass.
pub fn crack_tank<Filter: bevy::ecs::query::QueryFilter>(
    tanks: &mut Query<(&mut Tank, &Pos), Filter>,
    at: Vec2,
    damage: f32,
) {
    const NEAR: f32 = 0.5;
    for (mut tank, middle) in tanks {
        let away = (at - middle.tile).abs().max_element();
        if away < TANK + NEAR {
            tank.left -= damage;
        }
    }
}

/// What ran out of a tank, or what it has spat: for how many seconds yet, and how wide.
#[derive(Component)]
pub struct Gas(f32, f32);

/// On its way to where it will lie, in so many seconds.
#[derive(Component)]
pub struct Spit(f32);

/// What it has to remember besides its `Bout`.
#[derive(Component, Default)]
pub struct Kept {
    /// How often it has been in a tank, or on its way there.
    visits: usize,
    /// The one it wants into, or stands in.
    tank: Vec2,
    /// What it did last, and how often it still spits.
    last: u8,
    more: u32,
    /// The seat of whoever it spits at, and where they were a moment ago.
    whom: usize,
    was: Vec2,
    /// Moves since it was last out of breath.
    chain: u32,
    /// It reels, and does not only rest.
    is_open: bool,
}

/// A small one that has split off it. It cannot be hurt, and is gone when the big one is.
#[derive(Component)]
pub struct Copied {
    /// On which side of the big one it keeps, 1 or -1.
    side: f32,
    /// What it still has to do, and in how many seconds: the way of a lunge, or a blow all around.
    next: Option<(f32, Option<Vec2>)>,
    /// What it does right now, and for how long.
    does: Option<(f32, Option<Vec2>)>,
    facing: Vec2,
    act: (Act, f32),
    stride: f32,
}

pub(super) fn fight() -> ScheduleConfigs<ScheduleSystem> {
    (swing_at_glass, burst, go_on, settle, follow, spread).chain()
}

/// The bar does to glass what bullets do.
fn swing_at_glass(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos)>,
    mut tanks: Query<(&mut Tank, &Pos), Without<Player>>,
) {
    let turn = run.turn();
    for (player, from) in &players {
        // Only in the step in which it begins.
        if player.swing != SWING_SECONDS || player.aboard {
            continue;
        }
        run.turn_to(player.who);
        for (mut tank, at) in &mut tanks {
            let near = at.tile + (from.tile - at.tile).clamp_length_max(TANK);
            if swing_reaches(from.tile, player.facing, near) {
                tank.left -= run.blow();
                let there = Pos::at(near, 12.0);
                let glass = Color::srgb(0.7, 1.4, 1.2);
                spray(&mut commands, &art, there, Layer::NearSide, glass, 6);
                effects.jolt(1.5);
                cues.write(Cue::HitsIron.at(near));
            }
        }
    }
    run.turn_to(turn);
}

/// Broken glass lets everything out.
fn burst(
    mut commands: Commands,
    art: Res<Art>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    mut tanks: Query<(Entity, &Tank, &Pos, &mut Sprite, &mut Anchor)>,
) {
    let in_order = tanks.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, _, at, mut sprite, mut anchor) in in_order.filter(|(_, tank, ..)| tank.left <= 0.0)
    {
        let look = Look::Institute(Piece::Vat(Vat::Broken));
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
        commands.entity(entity).remove::<(Tank, Glow, Soft)>();
        commands.spawn((crate::InRun, AtStop, Gas(GAS_LASTS, GAS_REACHES), *at));
        let (glass, layer) = (Color::srgb(0.55, 0.95, 0.85), Layer::NearSide);
        spray(&mut commands, &art, *at, layer, glass, 26);
        chunks(&mut commands, &art, *at, layer, glass, 14);
        ring(&mut commands, &art, *at, layer, glass, GAS_REACHES);
        effects.jolt(6.0);
        cues.write(Cue::GlassBreaks.at(at.tile));
    }
}

/// How far it gets that way before something stands there.
fn way_free(ground: &Ground, from: Vec2, way: Vec2, far: f32) -> f32 {
    const STEP: f32 = 0.2;
    let mut gone = 0.0;
    while gone < far {
        let at = from + way * gone;
        if ground
            .slide(at, way * STEP, false)
            .distance(at + way * STEP)
            > 0.01
        {
            break;
        }
        gone += STEP;
    }
    gone.min(far)
}

fn go_on(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    gas: Query<(&Gas, &Pos), Without<Stranger>>,
    mut tanks: Query<(&mut Tank, &Pos, &mut Sprite, &mut Anchor), Without<Stranger>>,
    mut copies: Query<&mut Copied>,
    mut bosses: Query<(
        Entity,
        &mut Stranger,
        &mut Bout,
        Option<&mut Kept>,
        &mut Pos,
    )>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || !run.is_docked() {
        return;
    }
    let boss = bosses
        .iter_mut()
        .find(|(_, other, ..)| other.breed == Breed::Specimen && other.can_be_hurt());
    let Some((entity, mut boss, mut bout, kept, mut pos)) = boss else {
        return;
    };
    let Some(mut kept) = kept else {
        commands.entity(entity).insert(Kept::default());
        return;
    };
    // Whoever is outside and stands, by their seats.
    let mut people: Vec<(usize, Vec2)> = players
        .iter()
        .filter(|(player, _)| {
            let stands = run.person(player.who).is_some_and(|it| it.fallen.is_none());
            stands && !player.aboard
        })
        .map(|(player, at)| (player.who, at.tile))
        .collect();
    people.sort_by_key(|(who, _)| *who);
    let here = pos.tile;
    let closest = people
        .iter()
        .map(|(_, at)| *at)
        .min_by(|a, b| here.distance(*a).total_cmp(&here.distance(*b)));

    let sees = |at: Vec2| {
        let far = here.distance(at);
        far < FEELS || far < NOTICES && ground.is_clear(here, at)
    };
    if bout.phase == 0 {
        boss.perform_over(0.2, Act::Waiting, 0.0);
        if boss.health_share() < 1.0 || closest.is_some_and(sees) {
            (bout.phase, bout.step, bout.clock) = (1, RESTS, 0.9);
            effects.jolt(5.0);
            cues.write(Cue::Roars.at(here));
        }
        return;
    }
    // It waits for whoever has gone aboard, and does not heal meanwhile.
    let Some(closest) = closest else {
        boss.perform_over(0.2, Act::Idle, 0.0);
        if matches!(bout.step, STALKS | RESTS) {
            (bout.step, bout.clock) = (STALKS, 1.0);
            return;
        }
        if bout.step == HEALS_UP {
            return;
        }
        (bout.step, bout.clock) = (RESTS, 0.5);
        return;
    };

    let share = boss.health_share();
    let is_free = matches!(bout.step, STALKS | RESTS | FLEES);
    if is_free && (bout.phase < 2 && share < PHASES[0] || bout.phase < 3 && share < PHASES[1]) {
        bout.phase += 1;
        (bout.step, bout.clock, kept.is_open) = (RESTS, 1.0, false);
        kept.chain = 0;
        effects.jolt(8.0);
        cues.write(Cue::Roars.at(here));
        let pale = Color::srgb(0.6, 1.5, 1.2);
        ring(&mut commands, &art, *pos, Layer::NearSide, pale, 3.0);
        if bout.phase == 2 {
            say.write(Say::new("It splits. The small ones do the same."));
            for side in [1.0, -1.0] {
                split_off(&mut commands, &art, *pos, side);
            }
        } else {
            say.write(Say::new("It will not go back into the glass."));
            let raw = Vec3::new(1.0, 0.3, 0.25);
            surround(&mut commands, &art, (entity, *pos), raw, (8, 1.1, 14.0));
        }
        return;
    }
    let phase = usize::from(bout.phase.clamp(1, 3) - 1);
    let is_slow = (gas.iter()).any(|(gas, at)| at.tile.distance(here) < gas.1);
    let pace = if is_slow { SLOWED } else { 1.0 };
    bout.clock -= dt;

    match bout.step {
        STALKS => {
            let wants = WANTS_A_TANK.get(kept.visits).is_some_and(|at| share < *at);
            let glass = tanks.iter().map(|(_, at, ..)| at).min_by(|a, b| {
                let away = |at: &Pos| at.tile.distance(here);
                away(a).total_cmp(&away(b)).then(by_place(a, b))
            });
            if let Some(glass) = glass.filter(|_| wants && bout.phase < 3) {
                kept.visits += 1;
                kept.tank = glass.tile;
                bout.step = FLEES;
                cues.write(Cue::Roars.at(here));
                say.write(Say::new("It goes for a tank. Break the glass."));
                boss.perform_over(0.2, Act::Idle, 0.0);
                return;
            }
            // Slowed as well, or it would only do everything on the spot.
            bout.clock += dt * (1.0 - pace);
            let near: Vec<(usize, Vec2)> =
                people.iter().copied().filter(|(_, at)| sees(*at)).collect();
            if bout.clock > 0.0 || near.is_empty() {
                walk(
                    &ground,
                    &mut boss,
                    &mut pos,
                    (closest, 1.3),
                    WALKS[phase] * pace * dt,
                );
                return;
            }
            // Someone else each time.
            let (whom, target) = near[bout.count as usize % near.len()];
            let away = target - here;
            let way = away.normalize_or(Vec2::Y);
            boss.facing = way;
            let far = away.length();
            let moves = [
                // With that it begins, so that one sees what it is.
                (GATHERS, far < LUNGES_FROM || bout.count == 0),
                (SWEEPS, far < SWEEPS_FROM && bout.count > 0),
                (SPITTING, far > SPITS_FROM && bout.count > 0),
            ];
            let kind = draw(&mut run, &moves, kept.last).unwrap_or(GATHERS);
            kept.last = kind;
            bout.count += 1;
            kept.chain += 1;
            cues.write(Cue::RiderBreathes.at(here));
            if kind == SPITTING {
                (bout.step, bout.clock) = (SPITTING, 0.2);
                (kept.more, kept.whom, kept.was) = (SPITS[phase], whom, target);
                boss.perform(0.2);
                return;
            }
            let sweeps = kind == SWEEPS;
            let (blow, warns, damage) = if sweeps {
                bout.step = SWEEPS;
                bout.clock = SWEEP_WARNS;
                (SWEEP, SWEEP_WARNS, 18.0)
            } else {
                let far = way_free(&ground, here, way, away.length() + LUNGES_PAST);
                let warns = LUNGE_WARNS[phase];
                bout.step = GATHERS;
                bout.clock = warns - JUMPS_BEFORE;
                bout.aim = way * far;
                let reach = Reach::Lane {
                    // Its arms reach a little further than its middle gets.
                    along: way * (far + 0.6),
                    half: LUNGE_HALF,
                };
                (reach, warns, 20.0)
            };
            omen(
                &mut commands,
                &art,
                here,
                Omen {
                    reach: blow,
                    left: warns,
                    damage,
                    push: 6.0,
                },
            );
            let does = (!sweeps).then_some(bout.aim);
            for mut copied in &mut copies {
                copied.next = Some((LATE_BY, does));
            }
            boss.perform(0.2);
        }
        SPITTING => {
            // It keeps coming meanwhile.
            let far = WALKS[phase] * 0.7 * pace * dt;
            walk(&ground, &mut boss, &mut pos, (closest, 1.6), far);
            boss.facing = (closest - here).normalize_or(boss.facing);
            if bout.clock > 0.0 {
                return;
            }
            if kept.more == 0 {
                rest(&mut bout, &mut kept, None);
                return;
            }
            // Where they are, and then where they are going.
            let still_there = people.iter().find(|(who, _)| *who == kept.whom);
            let target = still_there.map_or(closest, |(_, at)| *at);
            let ahead = match kept.more % 2 {
                0 => (target - kept.was).normalize_or_zero() * AHEAD,
                _ => Vec2::ZERO,
            };
            let at = ground.slide(target, ahead, false);
            kept.was = target;
            kept.more -= 1;
            bout.clock = SPITS_EVERY;
            cues.write(Cue::Swing.at(here));
            spit(&mut commands, &art, *pos, at);
        }
        GATHERS => {
            boss.perform(0.2);
            // It draws back, and that far it has to come again.
            let back = -bout.aim.normalize_or_zero() * DRAWS_BACK * dt;
            pos.tile = ground.slide(here, back, false);
            bout.aim += here - pos.tile;
            if bout.clock <= 0.0 {
                (bout.step, bout.clock) = (LUNGES, LUNGE_SECONDS);
                cues.write(Cue::Leaps.at(here));
            }
        }
        LUNGES => {
            let step = bout.aim * (dt / LUNGE_SECONDS);
            pos.tile = ground.slide(here, step, false);
            boss.perform_over(0.2, Act::Leap, 0.0);
            if bout.clock > 0.0 {
                return;
            }
            effects.jolt(3.0);
            cues.write(Cue::Lands.at(pos.tile));
            // Whoever stands behind a tank lets it do the work.
            let ahead = pos.tile + bout.aim.normalize_or_zero() * 0.8;
            let glass = tanks
                .iter_mut()
                .find(|(_, at, ..)| (at.tile - ahead).abs().max_element() < TANK + 0.2);
            let hits_glass = glass.map(|(mut tank, ..)| tank.left = 0.0).is_some();
            if hits_glass {
                say.write(Say::new("It has run into the glass."));
            }
            rest(&mut bout, &mut kept, hits_glass.then_some(IN_THE_GLASS));
        }
        SWEEPS => {
            if bout.clock > 0.0 {
                boss.perform(0.2);
                return;
            }
            boss.perform_over(0.3, Act::Attack, 0.0);
            rest(&mut bout, &mut kept, None);
        }
        RESTS => {
            let act = if kept.is_open { Act::Reel } else { Act::Idle };
            boss.perform_over(0.2, act, 0.0);
            if !kept.is_open {
                boss.facing = (closest - here).normalize_or(boss.facing);
            }
            if bout.clock <= 0.0 {
                (bout.step, bout.clock, kept.is_open) = (STALKS, WAITS[phase], false);
            }
        }
        FLEES => {
            let glass = tanks.iter_mut().find(|(_, at, ..)| at.tile == kept.tank);
            let Some((_, _, mut sprite, mut anchor)) = glass else {
                say.write(Say::new("It has nowhere to go."));
                rest(&mut bout, &mut kept, Some(IN_THE_GLASS));
                return;
            };
            // Up to the glass, since nobody gets to its middle.
            let beside = kept.tank + (here - kept.tank).normalize_or(Vec2::X) * BESIDE;
            if here.distance(kept.tank) > BESIDE + 0.3 {
                walk(
                    &ground,
                    &mut boss,
                    &mut pos,
                    (beside, 0.1),
                    WALKS[phase] * 1.3 * pace * dt,
                );
                return;
            }
            let look = Look::Institute(Piece::Vat(Vat::Taken));
            art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
            pos.tile = kept.tank;
            boss.burns = 0.0;
            boss.perform_over(0.2, Act::Waiting, 0.0);
            (bout.step, bout.clock) = (HEALS_UP, HEALS_FOR);
            cues.write(Cue::StepIn.at(kept.tank));
        }
        _ => {
            boss.perform_over(0.2, Act::Waiting, 0.0);
            let glass = tanks.iter_mut().find(|(_, at, ..)| at.tile == kept.tank);
            let is_torn_out = glass.is_none();
            if let Some((mut tank, ..)) = glass {
                boss.heal(HEALS * dt);
                // Over the rim, at whoever does not break the glass.
                let beat = (bout.clock / SPITS_FROM_THE_TANK).floor();
                if beat != ((bout.clock + dt) / SPITS_FROM_THE_TANK).floor() && beat >= 0.0 {
                    let near = people.iter().filter(|(_, at)| at.distance(here) < NOTICES);
                    let near: Vec<Vec2> = near.map(|(_, at)| *at).collect();
                    if !near.is_empty() {
                        cues.write(Cue::Swing.at(here));
                        spit(&mut commands, &art, *pos, near[beat as usize % near.len()]);
                    }
                }
                if bout.clock > 0.0 {
                    return;
                }
                tank.left = 0.0;
            }
            // To the side on which it is wanted.
            let beside = (0..8)
                .map(|turn| Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4))
                .map(|way| kept.tank + way * (TANK + 1.2))
                .filter(|at| ground.is_open(at.floor().as_ivec2(), false))
                .min_by(|a, b| closest.distance(*a).total_cmp(&closest.distance(*b)));
            pos.tile = beside.unwrap_or(kept.tank);
            rest(&mut bout, &mut kept, is_torn_out.then_some(TORN_OUT));
            cues.write(Cue::Roars.at(kept.tank));
        }
    }
}

/// After a move. With an opening it reels that long, and else it goes on.
fn rest(bout: &mut Bout, kept: &mut Kept, opening: Option<f32>) {
    let is_spent = bout.phase == 3 && kept.chain >= CHAIN;
    let opening = opening.or(is_spent.then_some(OUT_OF_BREATH));
    if opening.is_some() {
        kept.chain = 0;
    }
    kept.is_open = opening.is_some();
    let waits = WAITS[usize::from(bout.phase.clamp(1, 3) - 1)];
    (bout.step, bout.clock) = opening.map_or((STALKS, waits), |opening| (RESTS, opening));
}

/// One sees it fly, and where it comes down it stays for a while.
fn spit(commands: &mut Commands, art: &Art, from: Pos, to: Vec2) {
    const MOUTH: f32 = 30.0;
    const RISES: f32 = 46.0;
    let (left, far, damage) = SPIT;
    let blow = Omen {
        reach: Reach::Circle(far),
        left,
        damage,
        push: 3.0,
    };
    let blow = omen(commands, art, to, blow);
    commands.entity(blow).insert(Spit(left));
    for size in [7.0, 5.0, 3.0] {
        let flies = Particle {
            drift: (to - from.tile) / left,
            rise: RISES,
            gravity: 2.0 * (MOUTH + RISES * left) / (left * left),
            left,
        };
        let at = Pos::at(from.tile, MOUTH + 7.0 - size);
        let green = Color::srgb(0.5, 1.9, 1.4);
        commands.spawn((speck(art, green, size), flies, at, Layer::NearSide));
    }
}

/// What it has spat has landed.
fn settle(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut spat: Query<(Entity, &mut Spit, &Pos)>,
) {
    let dt = time.delta_secs();
    let in_order = spat.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut spit, at) in in_order {
        spit.0 -= dt;
        if spit.0 <= dt {
            commands.entity(entity).remove::<Spit>();
            commands.spawn((crate::InRun, AtStop, Gas(PUDDLE_LASTS, SPIT.1), *at));
            let green = Color::srgb(0.5, 1.6, 1.2);
            spray(&mut commands, &art, *at, Layer::NearSide, green, 16);
        }
    }
}

/// Towards a place, until it is this close to it.
fn walk(ground: &Ground, boss: &mut Stranger, pos: &mut Pos, (to, close): (Vec2, f32), far: f32) {
    let from = pos.tile;
    let goal = match ground.is_clear(from, to) {
        true => Some(to),
        false => ground.waypoint(from, to, false, None),
    };
    let way = goal.map_or(Vec2::ZERO, |goal| goal - from);
    if from.distance(to) < close || way == Vec2::ZERO {
        boss.facing = (to - from).normalize_or(boss.facing);
        boss.perform_over(0.2, Act::Idle, 0.0);
        return;
    }
    pos.tile = ground.slide(from, way.clamp_length_max(far), false);
    boss.facing = way.normalize_or(boss.facing);
    boss.perform_over(0.2, Act::Walk, from.distance(pos.tile));
}

fn split_off(commands: &mut Commands, art: &Art, from: Pos, side: f32) {
    let copied = Copied {
        side,
        next: None,
        does: None,
        facing: Vec2::Y,
        act: (Act::Idle, 0.0),
        stride: 0.0,
    };
    let glow = Glow::new(BROTH, 40.0, 0.7).lifted(16.0);
    commands.spawn((
        crate::InRun,
        AtStop,
        copied,
        from,
        Layer::NearSide,
        Soft,
        glow,
        art.sprite(Look::Dot),
    ));
}

/// The small ones keep beside it, and do what it has done.
fn follow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    creatures: Res<Creatures>,
    bosses: Query<(&Stranger, &Bout, &Pos), Without<Copied>>,
    omens: Query<Entity, With<Omen>>,
    mut copies: Query<(Entity, &mut Copied, &mut Pos, &mut Sprite, &mut Anchor)>,
) {
    const KEEPS: Vec2 = Vec2::new(-0.8, 2.3);
    const HURRIES: f32 = 4.6;
    const COPY_REACHES: f32 = 1.4;
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || copies.is_empty() {
        return;
    }
    let boss = bosses
        .iter()
        .find(|(other, ..)| other.breed == Breed::Specimen && other.can_be_hurt());
    let Some((boss, _, home)) = boss.filter(|(_, bout, _)| bout.phase < 3) else {
        // What the dead one has announced does not come any more.
        if boss.is_none() {
            omens.iter().for_each(|it| commands.entity(it).despawn());
        }
        for (entity, _, at, ..) in &copies {
            let pale = Color::srgb(0.6, 1.5, 1.2);
            spray(&mut commands, &art, *at, Layer::NearSide, pale, 16);
            commands.entity(entity).despawn();
        }
        return;
    };
    // In the order in which they stand, since they announce blows. The two never stand in one place.
    let in_order = copies.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (_, mut copied, mut pos, mut sprite, mut anchor) in in_order {
        let here = pos.tile;
        let mut act = Act::Idle;
        if let Some((left, does)) = copied.does {
            // It jumps when its blow comes down.
            let is_on_its_way = left < LUNGE_SECONDS;
            act = match (is_on_its_way, does) {
                (false, _) => Act::Wind,
                (_, Some(_)) => Act::Leap,
                _ => Act::Attack,
            };
            if let Some(along) = does.filter(|_| is_on_its_way) {
                pos.tile = ground.slide(here, along * (dt / LUNGE_SECONDS), false);
            }
            copied.does = (left > dt).then_some((left - dt, does));
        } else if let Some((left, does)) = copied.next {
            copied.next = (left > dt).then_some((left - dt, does));
            if copied.next.is_none() {
                let lunge = does.map(|along| {
                    let way = along.normalize_or(Vec2::Y);
                    way * way_free(&ground, here, way, along.length())
                });
                copied.facing = lunge.map_or(copied.facing, |along| along.normalize_or(Vec2::Y));
                let reach = match lunge {
                    Some(along) => Reach::Lane { along, half: 0.45 },
                    None => Reach::Circle(COPY_REACHES),
                };
                let blow = Omen {
                    reach,
                    left: COPY_WARNS,
                    damage: 10.0,
                    push: 4.0,
                };
                omen(&mut commands, &art, here, blow);
                copied.does = Some((COPY_WARNS + LUNGE_SECONDS / 2.0, lunge));
            }
        } else {
            let ahead = boss.facing.normalize_or(Vec2::Y);
            let place = home.tile + ahead * KEEPS.x + ahead.perp() * KEEPS.y * copied.side;
            let way = place - here;
            if way.length() > 0.2 {
                pos.tile = ground.slide(here, way.clamp_length_max(HURRIES * dt), false);
                copied.stride += here.distance(pos.tile);
                copied.facing = way;
                act = Act::Walk;
            } else {
                copied.facing = ahead;
            }
        }
        copied.act = match copied.act {
            (before, since) if before == act => (act, since + dt),
            _ => (act, 0.0),
        };
        let look = Look::Creature {
            who: Creature::Copied,
            frame: creatures.frame(Creature::Copied, act, copied.act.1, copied.stride),
            direction: direction_index(copied.facing),
        };
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
    }
}

/// The gas lies there for a while and takes the warmth of whoever stands in it.
fn spread(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    players: Query<(&Player, &Pos), Without<Gas>>,
    mut gas: Query<(Entity, &mut Gas, &Pos)>,
) {
    const PUFFS: f32 = 26.0;
    let dt = time.delta_secs().min(0.05);
    let turn = run.turn();
    let mut is_in_it = [false; crate::run::SEATS];
    let in_order = gas.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut gas, at) in in_order {
        gas.0 -= dt;
        if gas.0 <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        for (player, there) in &players {
            is_in_it[player.who] |= !player.aboard && there.tile.distance(at.tile) < gas.1;
        }
        let share = gas.1 / GAS_REACHES;
        if chance.0.f32() < dt * PUFFS * share {
            let way = Vec2::from_angle(chance.0.f32() * std::f32::consts::TAU);
            let far = ops::sqrt(chance.0.f32()) * gas.1;
            commands.spawn((
                speck(&art, Color::srgb(0.72, 0.95, 0.95), 4.0),
                Particle {
                    drift: way * 0.2,
                    rise: 5.0,
                    gravity: 0.0,
                    left: 1.3,
                },
                Cloud {
                    seconds: 1.3,
                    from: Vec2::new(8.0, 5.0) * share.max(0.5),
                    to: Vec2::new(30.0, 16.0) * share.max(0.5),
                    alpha: 0.42,
                },
                Pos::at(at.tile + way * far, 3.0),
                Layer::NearSide,
                Nudge(0.4),
            ));
        }
    }
    for who in (0..is_in_it.len()).filter(|who| is_in_it[*who]) {
        run.turn_to(who);
        if run.me.fallen.is_none() {
            run.lose(GAS_TAKES * dt, Toll::Cold);
        }
    }
    run.turn_to(turn);
}
