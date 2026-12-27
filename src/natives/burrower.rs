//! `Breed::Burrower`. It swims under the snow, where nobody can hit it, and one only sees the crack that
//! runs after them. Whoever stands still for too long has it come up right under their feet, and then it
//! lies open for a while. Rock and floors stop it: there it has to come out and walk.

use bevy::prelude::*;

use crate::{
    art::{Art, FISSURES, Look, creatures::Act},
    bosses::{Bout, Omen, Reach, omen},
    effects::{Effects, Particle, Settles, Vanishes, ring, speck, spray},
    flare::Shunned,
    ground::Ground,
    iso::{Born, Layer, Nudge, Pos, by_turn},
    player::Player,
    run::Run,
    sound::{Cue, CueAt},
    stops::AtStop,
    strangers::{Breed, Stranger},
};

// The steps of its `Bout`.
/// Under the snow, on its way. The clock counts how long its prey has stood still.
const SWIMS: u8 = 0;
/// Below its prey, and about to break out.
const RISES: u8 = 1;
/// Out of the snow with nothing under it.
const LIES: u8 = 2;
/// Walks like the others, because something was in the way.
const WALKS: u8 = 3;

/// Tiles from which it feels steps in the snow.
const FEELS: f32 = 11.0;
/// Tiles per second. Whoever walks gets away from it.
const SWIMS_AT: f32 = 3.4;
/// Whoever has not left a circle of this size for so many seconds stands still.
const STANDS_IN: f32 = 1.1;
const PATIENCE: f32 = 1.0;
const RISES_FOR: f32 = 0.7;
const REACH: f32 = 1.2;
const DAMAGE: f32 = 16.0;
const BITES_FOR: f32 = 0.3;
const LIES_FOR: f32 = 2.2;
const WALKS_FOR: f32 = 4.0;
/// Seconds after a dive that do not count as standing still.
const FORGIVES: f32 = 1.2;
/// Tiles between two cracks that it leaves behind.
const TEARS_EVERY: f32 = 0.45;

const SNOW: Color = Color::srgb(0.86, 0.94, 1.0);

/// The snow splits above something that moves under it, and closes again.
pub fn tear(commands: &mut Commands, art: &Art, at: Vec2, size: f32, seconds: f32) {
    let kind = (at.x * 3.0 + at.y * 5.0).rem_euclid(f32::from(FISSURES)) as u8;
    let (mut sprite, anchor) = art.sprite(Look::Fissure(kind.min(FISSURES - 1)));
    sprite.custom_size = Some(Vec2::new(36.0, 18.0) * size);
    commands.spawn((
        crate::InRun,
        AtStop,
        sprite,
        anchor,
        Vanishes::after(seconds),
        Pos::at(at, 0.0),
        Layer::Ground,
        Nudge(32.2),
    ));
    for index in 0..(3.0 * size) as u8 {
        let around = Vec2::from_angle(f32::from(index) * 2.4 + at.x * 7.0);
        commands.spawn((
            speck(art, SNOW, 1.0 + f32::from(index % 2)),
            Particle {
                drift: around * 0.7 * size,
                rise: 34.0 + f32::from(index % 3) * 14.0,
                gravity: 190.0,
                left: 0.45,
            },
            Settles(0.0),
            Pos::at(at + around * 0.2 * size, 1.0),
            Layer::NearSide,
        ));
    }
}

/// Moves something under the snow, and tears the snow open above it every so often.
pub fn swim(commands: &mut Commands, art: &Art, at: &mut Pos, to: Vec2, (size, every): (f32, f32)) {
    let before = at.tile;
    at.tile = to;
    // The marks lie on a grid, so nobody has to remember the last one.
    let mark = |at: Vec2| (at / every).floor();
    if mark(before) != mark(to) {
        tear(commands, art, to, size, 1.6);
    }
}

pub(super) fn act(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    run: Res<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    lights: Query<(&Pos, &Shunned), Without<Stranger>>,
    mut burrowers: Query<(Entity, &mut Stranger, &mut Pos, &Born, Option<&mut Bout>)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || !run.is_docked() {
        return;
    }
    let mut people: Vec<_> = players
        .iter()
        .filter(|(player, _)| !player.aboard && player.leap.is_none())
        .filter(|(player, _)| (run.person(player.who)).is_some_and(|it| it.fallen.is_none()))
        .map(|(player, at)| (player.who, at.tile))
        .collect();
    people.sort_by_key(|(who, _)| *who);
    let is_floor = |at: Vec2| ground.indoors.contains(&at.floor().as_ivec2());
    let is_lit = |at: Vec2| (lights.iter()).any(|(light, reach)| light.tile.distance(at) < reach.0);
    let mut all: Vec<_> = burrowers
        .iter_mut()
        .filter(|(_, other, ..)| other.breed == Breed::Burrower && other.is_awake())
        .collect();
    all.sort_by(|a, b| by_turn(&(&*a.2, a.3), &(&*b.2, b.3)));
    for (entity, mut other, mut at, _, bout) in all {
        let Some(mut bout) = bout else {
            commands.entity(entity).insert(Bout::default());
            continue;
        };
        // Whoever goes for the train walks there.
        if other.aboard || other.is_a_visitor() {
            if other.is_under() {
                other.come_up();
                other.perform(0.0);
            }
            continue;
        }
        match bout.step {
            SWIMS => {
                if !other.is_under() {
                    if is_floor(at.tile) {
                        continue;
                    }
                    other.dive();
                }
                other.perform_as(Act::Idle, 1.0);
                let away = |tile: Vec2| tile.distance(at.tile);
                let prey = people
                    .iter()
                    .map(|(_, tile)| *tile)
                    .filter(|tile| away(*tile) < FEELS)
                    .min_by(|a, b| away(*a).total_cmp(&away(*b)));
                let Some(prey) = prey else {
                    bout.clock = 0.0;
                    continue;
                };
                if prey.distance(bout.aim) > STANDS_IN {
                    bout.aim = prey;
                    bout.clock = bout.clock.min(0.0);
                }
                bout.clock += dt;
                other.facing = (prey - at.tile).normalize_or(other.facing);
                let step = (prey - at.tile).clamp_length_max(SWIMS_AT * dt);
                let goes = ground.slide(at.tile, step, false);
                if is_lit(goes) && !is_lit(at.tile) {
                    // It waits at the edge of the light, like all of them.
                    bout.clock = 0.0;
                    continue;
                }
                let is_there = at.tile.distance(prey) < REACH * 0.8;
                let is_stopped = goes.distance(at.tile) < step.length() * 0.35;
                if !is_there && (is_stopped || is_floor(goes)) {
                    other.come_up();
                    other.perform(0.0);
                    other.rouse();
                    (bout.step, bout.clock) = (WALKS, WALKS_FOR);
                    spray(&mut commands, &art, *at, Layer::NearSide, SNOW, 18);
                    cues.write(Cue::IceCracks.at(at.tile));
                    continue;
                }
                swim(&mut commands, &art, &mut at, goes, (0.8, TEARS_EVERY));
                if is_there && bout.clock > PATIENCE && !is_lit(prey) && !is_floor(prey) {
                    let blow = Omen {
                        reach: Reach::Circle(REACH),
                        left: RISES_FOR,
                        damage: DAMAGE,
                        push: 6.0,
                    };
                    omen(&mut commands, &art, prey, blow);
                    cues.write(Cue::IceCracks.at(prey));
                    (bout.step, bout.clock, bout.aim) = (RISES, RISES_FOR, prey);
                }
            }
            RISES => {
                other.perform_as(Act::Idle, 1.0);
                bout.clock -= dt;
                let step = (bout.aim - at.tile).clamp_length_max(SWIMS_AT * dt);
                let goes = at.tile + step;
                swim(&mut commands, &art, &mut at, goes, (0.8, 0.2));
                if bout.clock <= 0.0 {
                    at.tile = bout.aim;
                    other.come_up();
                    (bout.step, bout.clock) = (LIES, BITES_FOR + LIES_FOR);
                    tear(&mut commands, &art, at.tile, 1.6, LIES_FOR);
                    spray(&mut commands, &art, *at, Layer::NearSide, SNOW, 26);
                    ring(&mut commands, &art, *at, Layer::NearSide, SNOW, REACH);
                    effects.jolt(2.0);
                    cues.write(Cue::IceBreaks.at(at.tile));
                }
            }
            LIES => {
                bout.clock -= dt;
                let act = if bout.clock > LIES_FOR {
                    Act::Attack
                } else {
                    Act::Reel
                };
                other.perform_as(act, 1.0);
                if bout.clock <= 0.0 {
                    spray(&mut commands, &art, *at, Layer::NearSide, SNOW, 14);
                    (bout.step, bout.clock) = (SWIMS, -FORGIVES);
                }
            }
            _ => {
                bout.clock -= dt;
                if bout.clock <= 0.0 && !is_floor(at.tile) {
                    spray(&mut commands, &art, *at, Layer::NearSide, SNOW, 14);
                    (bout.step, bout.clock) = (SWIMS, -FORGIVES);
                }
            }
        }
    }
}
