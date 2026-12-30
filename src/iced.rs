//! People who froze where they stood. They are dead: nobody of them moves, looks up or comes after anybody.
//! Each stop has one small scene, and whatever hits one of them turns them into ice.

use bevy::{ecs::query::QueryFilter, platform::collections::HashSet, prelude::*};

use crate::{
    art::{
        Art, Look,
        figures::Pose::{self, *},
    },
    effects::{Met, chunks, spray},
    ground::Ground,
    iso::{Layer, Pos, by_place},
    lamps::Soft,
    sound::{Cue, CueAt},
    spots::UnderTheHill,
    stops::{AtStop, MAP_CORNER, Stop},
    view::Glow,
    wardrobe::Skin::{self, *},
};

const SHARDS: Color = Color::srgb(0.66, 0.86, 0.94);
/// How close a shot has to come, in tiles.
const GIRTH: f32 = 0.45;

#[derive(Component)]
pub struct Iced {
    cell: IVec2,
    /// Two shots can meet them in the same moment.
    has_burst: bool,
}

/// The cell on the map of the stop, who it is, what they were doing, and which of the eight ways they look.
type Person = ([i32; 2], Skin, Pose, u8);

fn scene(stop: Stop) -> &'static [Person] {
    match stop {
        // Two are still waiting for the train, and the conductor has something to tell them.
        Stop::Halt => &[
            ([5, 15], Conductor, Reaches, 7),
            ([7, 13], Student, Carries, 3),
            ([8, 14], Hunter, Idle, 3),
        ],
        // Two hands on one crate.
        Stop::ColdStore => &[
            ([11, 9], Lineman, Reaches, 7),
            ([13, 7], Trapper, Reaches, 3),
        ],
        Stop::Yard => &[([13, 13], Welder, Carries, 1)],
        Stop::Timber => &[([12, 10], Trapper, Carries, 7), ([13, 9], Hunter, Idle, 3)],
        // On the way to the switch of the lamps.
        Stop::Signals => &[([13, 7], Lineman, Reaches, 1)],
        // They look out at the ship.
        Stop::Lake => &[([6, 15], Fisher, Idle, 0), ([5, 16], Hiker, Breathing, 0)],
        Stop::Express => &[([13, 8], Conductor, Reaches, 0)],
        // A family that has come out to see why it got cold.
        Stop::Village => &[
            ([17, 8], Trapper, Hurt, 1),
            ([18, 7], Nurse, Carries, 1),
            ([19, 6], Student, Idle, 2),
        ],
        Stop::Camp => &[([8, 6], Officer, Hurt, 0)],
        Stop::Pit => &[([11, 5], Miner, Carries, 1), ([20, 5], Miner, Reaches, 0)],
        // The queue in front of the shop. Somebody has left it.
        Stop::Boulevard => &[
            ([21, 9], Nurse, Idle, 2),
            ([21, 8], Hunter, Breathing, 2),
            ([21, 6], Student, Carries, 2),
            ([21, 5], Fisher, Idle, 2),
        ],
        // Neighbours, on the stairs with the shopping.
        Stop::TowerBlock => &[([8, 8], Nurse, Carries, 7), ([9, 7], Drifter, Idle, 3)],
        // Next to their car.
        Stop::Parking => &[([13, 2], Hiker, Reaches, 0), ([13, 4], Student, Carries, 1)],
        // In the lee of the sledge.
        Stop::Caravan => &[([12, 8], Hiker, Hurt, 1), ([12, 9], Drifter, Hurt, 1)],
        Stop::DrillCamp => &[
            ([16, 13], Welder, Reaches, 7),
            ([18, 11], Diver, Reaches, 3),
        ],
        // The door did not open for them any more.
        Stop::Laboratory => &[([9, 8], Nurse, Reaches, 3), ([11, 8], Officer, Idle, 3)],
        Stop::Ward => &[([12, 18], Nurse, Reaches, 3)],
        _ => &[],
    }
}

/// Every picture that the scenes need of somebody.
pub fn poses_of(skin: Skin) -> HashSet<(Pose, u8)> {
    let everybody = Stop::ALL.into_iter().flat_map(scene);
    let those = everybody.filter(|(_, who, ..)| *who == skin);
    those.map(|&(_, _, pose, way)| (pose, way)).collect()
}

#[cfg(test)]
pub fn tiles(stop: Stop) -> impl Iterator<Item = IVec2> {
    let cells = scene(stop).iter().map(|(cell, ..)| IVec2::from(*cell));
    cells.map(|cell| MAP_CORNER + cell)
}

pub fn stand(
    commands: &mut Commands,
    art: &Art,
    stop: Stop,
    offset: f32,
    blocked: &mut HashSet<IVec2>,
) {
    for &(cell, skin, pose, direction) in scene(stop) {
        let cell = MAP_CORNER + IVec2::from(cell);
        blocked.insert(cell);
        let mut person = commands.spawn((
            AtStop,
            Iced {
                cell,
                has_burst: false,
            },
            Pos::at(cell.as_vec2() + 0.5 + Vec2::Y * offset, 0.0),
            Layer::NearSide,
            art.sprite(Look::Iced {
                skin,
                pose,
                direction,
            }),
        ));
        if stop == Stop::Pit {
            let shimmer = Glow::new(Vec3::new(0.42, 0.8, 1.0), 70.0, 0.85).lifted(28.0);
            person.insert((UnderTheHill, Soft, shimmer));
        }
    }
}

/// Whoever a blow or a shot meets bursts. Says whether there was somebody.
pub fn shatter(
    commands: &mut Commands,
    art: &Art,
    ground: &mut Ground,
    cues: &mut MessageWriter<CueAt>,
    met: &mut MessageWriter<Met>,
    people: &mut Query<(Entity, &mut Iced, &Pos), impl QueryFilter>,
    (way, by): (Vec2, Option<usize>),
    hits: impl Fn(Vec2) -> bool,
) -> bool {
    let mut has_hit = false;
    let in_order = people.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut person, at) in in_order.filter(|(_, it, at)| !it.has_burst && hits(at.tile)) {
        has_hit = true;
        person.has_burst = true;
        commands.entity(entity).despawn();
        ground.unblock(person.cell);
        let chest = Pos::at(at.tile, 18.0);
        spray(commands, art, chest, Layer::NearSide, SHARDS, 34);
        chunks(commands, art, chest, Layer::NearSide, SHARDS, 18);
        cues.write(Cue::GlassBreaks.at(at.tile));
        met.write(Met {
            is_over: true,
            ..Met::of_a_thing(*at, way, SHARDS, by)
        });
    }
    has_hit
}

/// Whether a shot at this place meets somebody who stands there.
pub fn is_met(shot: Vec2, at: Vec2) -> bool {
    shot.distance(at) < GIRTH
}
