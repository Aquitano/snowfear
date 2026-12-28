//! The big one of the cutting floor. It throws a blade that comes back along its lane, and rushes at
//! people. Whoever stands in front of a tree when it does gets it stuck there, and the tree is gone.

use bevy::prelude::*;

use super::{
    Bout,
    moves::{Arena, Sweep, run_out},
};
use crate::{
    art::{Look, creatures::Act},
    effects::{Say, ring, spray},
    iso::{Layer, Pos, by_place},
    loot::{Rich, RichKind},
    sound::Cue,
    stops::Hides,
    strangers::{Breed, Stranger},
};

const CIRCLES: u8 = 0;
const AIMS: u8 = 1;
const RUSHES: u8 = 2;
const STUCK: u8 = 3;
const RESTS: u8 = 4;
const THROWS: u8 = 5;
const CATCHES: u8 = 6;

/// Below this share of its health it does not rest between two rushes any more.
pub(super) const RAGES: f32 = 0.4;
const AIMS_FOR: f32 = 0.75;
const RUSH: f32 = 11.0;
const RUSHES_FAR: f32 = 10.0;
const STUCK_FOR: f32 = 3.0;
const RESTS_FOR: f32 = 2.0;
const BLADE: f32 = 11.0;
const BLADE_FLIES: f32 = 8.5;
const STEEL: Color = Color::srgb(1.5, 1.7, 1.9);

pub(super) fn fight(
    mut arena: Arena,
    mut say: MessageWriter<Say>,
    trees: Query<(Entity, &Rich, &Pos), Without<Stranger>>,
    mut bosses: Query<(&mut Stranger, &mut Pos, &mut Bout)>,
) {
    let dt = arena.dt();
    if dt == 0.0 || !arena.run.is_docked() {
        return;
    }
    for (mut boss, mut pos, mut bout) in &mut bosses {
        if boss.breed != Breed::Sawyer || boss.health() <= 0.0 {
            continue;
        }
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        let mut standing: Vec<(Entity, IVec2, Pos)> = trees
            .iter()
            .filter(|(_, tree, _)| tree.kind == RichKind::Tree)
            .filter_map(|(entity, tree, at)| Some((entity, tree.cell?, *at)))
            .collect();
        standing.sort_by(|a, b| by_place(&a.2, &b.2));
        if boss.health_share() < RAGES && bout.phase == 0 {
            bout.phase = 1;
            arena.sounds(Cue::Roars, pos.tile);
            say.write(Say::new("It is furious. Let it rush into a tree."));
        }
        bout.clock -= dt;
        let is_over = bout.clock <= 0.0;
        match bout.step {
            CIRCLES => {
                let Some(prey) = prey else {
                    // Then it wanders like any other.
                    continue;
                };
                let away = pos.tile - prey;
                let around = away.normalize_or(Vec2::X);
                let side = if bout.count % 4 < 2 { 1.0 } else { -1.0 };
                let goal = prey + Vec2::from_angle(0.6 * side).rotate(around) * 5.5;
                boss.perform_as(Act::Walk, 0.1);
                boss.go_to(&arena.ground, &mut pos, goal, 4.4, dt);
                if !is_over || !arena.ground.is_clear(pos.tile, prey) {
                    continue;
                }
                let throws = bout.count % 3 == 2;
                bout.count += 1;
                if throws || !aim_rush(&mut arena, &standing, &pos, &mut bout, prey) {
                    throw(&mut arena, &pos, &mut bout, prey);
                }
                boss.facing = bout.aim - pos.tile;
            }
            AIMS if is_over => bout.step = RUSHES,
            RUSHES => {
                let way = bout.aim - pos.tile;
                boss.perform_as(Act::Leap, 0.1);
                boss.go(&arena.ground, &mut pos, way.clamp_length_max(RUSH * dt));
                let is_there = pos.tile.distance(bout.aim) < 0.05;
                // Something may have come into its way since.
                if !is_there && bout.clock > -1.5 {
                    continue;
                }
                let toward = boss.facing.normalize_or(Vec2::Y);
                let hit = standing.iter().find(|(.., tree)| {
                    let away = tree.tile - pos.tile;
                    away.length() < 1.4 && away.dot(toward) > 0.0
                });
                arena.effects.jolt(6.0);
                if let Some((tree, cell, at)) = hit {
                    fell(&mut arena, *tree, *cell, *at);
                    (bout.step, bout.clock) = (STUCK, STUCK_FOR);
                    continue;
                }
                // In its rage it goes on, and only every third one tires it.
                let goes_on = bout.phase > 0 && bout.count % 3 != 0;
                if let Some(prey) = prey.filter(|_| goes_on)
                    && aim_rush(&mut arena, &standing, &pos, &mut bout, prey)
                {
                    bout.count += 1;
                    boss.facing = bout.aim - pos.tile;
                } else {
                    (bout.step, bout.clock) = (RESTS, RESTS_FOR);
                }
            }
            THROWS if is_over => {
                let out = blade(pos.tile, bout.aim, 0.0);
                (bout.step, bout.clock) = (CATCHES, out.seconds() * 2.0);
                arena.hurl(out, STEEL);
                arena.sounds(Cue::Swing, pos.tile);
            }
            CATCHES => {
                boss.perform_as(Act::Attack, 0.1);
                let out = blade(pos.tile, bout.aim, 0.0);
                let is_back = |clock: f32| clock <= out.seconds();
                if is_back(bout.clock) && !is_back(bout.clock + dt) {
                    let back = Sweep {
                        from: out.to,
                        to: out.from,
                        ..out
                    };
                    arena.hurl(back, STEEL);
                }
                if is_over {
                    (bout.step, bout.clock) = (RESTS, RESTS_FOR);
                }
            }
            STUCK | RESTS if is_over => {
                bout.step = CIRCLES;
                bout.clock = if bout.phase > 0 { 0.4 } else { 1.2 };
            }
            STUCK | RESTS => boss.perform_as(Act::Reel, 0.1),
            _ => boss.perform(0.1),
        }
    }
}

fn blade(from: Vec2, to: Vec2, starts_in: f32) -> Sweep {
    Sweep {
        from,
        to,
        half: 0.6,
        starts_in,
        speed: BLADE,
        damage: 14.0,
    }
}

/// Marks the lane for a rush, unless there is no room for one.
fn aim_rush(
    arena: &mut Arena,
    trees: &[(Entity, IVec2, Pos)],
    pos: &Pos,
    bout: &mut Bout,
    prey: Vec2,
) -> bool {
    let trees: Vec<Vec2> = trees.iter().map(|(.., at)| at.tile).collect();
    let way = (prey - pos.tile).normalize_or(Vec2::Y);
    let (end, _) = run_out(&arena.ground, pos.tile, way, RUSHES_FAR, &trees);
    if end.distance(pos.tile) < 2.0 {
        return false;
    }
    arena.sweep(Sweep {
        from: pos.tile,
        to: end + way * 0.4,
        half: 0.8,
        starts_in: AIMS_FOR,
        speed: RUSH,
        damage: 20.0,
    });
    arena.sounds(Cue::Roars, pos.tile);
    (bout.step, bout.clock, bout.aim) = (AIMS, AIMS_FOR, end);
    true
}

/// Marks the lane of the blade, which strikes on the way out and on the way back.
fn throw(arena: &mut Arena, pos: &Pos, bout: &mut Bout, prey: Vec2) {
    let way = (prey - pos.tile).normalize_or(Vec2::Y);
    let far = pos.tile + way * BLADE_FLIES;
    let end = arena.ground.wall_between(pos.tile, far).unwrap_or(far);
    let out = blade(pos.tile, end, AIMS_FOR);
    arena.sweep(out);
    arena.sweep(Sweep {
        from: end,
        to: pos.tile,
        starts_in: AIMS_FOR + out.seconds(),
        ..out
    });
    (bout.step, bout.clock, bout.aim) = (THROWS, AIMS_FOR, end);
}

fn fell(arena: &mut Arena, tree: Entity, cell: IVec2, at: Pos) {
    let wood = Color::srgb_u8(156, 106, 67);
    let stump = arena.art.sprite(Look::Stump);
    arena
        .commands
        .entity(tree)
        .remove::<(Rich, crate::loot::Trembles, Hides)>()
        .insert((stump, Transform::default()));
    arena.ground.unblock(cell);
    let layer = Layer::NearSide;
    spray(&mut arena.commands, &arena.art, at, layer, wood, 30);
    let snow = Color::srgb(0.8, 0.86, 0.92);
    ring(&mut arena.commands, &arena.art, at, layer, snow, 2.0);
    arena.sounds(Cue::HitsWood, at.tile);
    arena.sounds(Cue::Breaks, at.tile);
}
