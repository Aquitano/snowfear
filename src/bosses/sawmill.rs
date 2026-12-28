//! The big one of the cutting floor. It circles, rushes at people, and throws a blade that it catches
//! somewhere else. Whoever stands in front of a tree when it rushes gets it stuck there, and the tree is
//! gone. It also cuts trees itself, so that they fall on whoever stands behind them. In its rage it rushes
//! three times in a row, and what lives in the woods comes to help it.

use bevy::prelude::*;

use super::{
    Bout, Reach,
    mind::{Mind, call, draw_back, step_up},
    moves::{Arena, Sweep, run_out},
};
use crate::{
    art::{Look, creatures::Act},
    effects::{chunks, ring, spray},
    iso::{Layer, Pos, by_place, project},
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
const CUTS: u8 = 7;
const SAWS: u8 = 8;
const GOES_TO_A_TREE: u8 = 9;

/// Below this share of its health it rushes three times before it is out of breath, and at the second one
/// it calls again.
pub(super) const RAGES: f32 = 0.4;
const CALLS_AGAIN: f32 = 0.15;
const IS_FURIOUS: Color = Color::srgb(1.45, 0.8, 0.7);
/// Tiles per second, seconds between two moves and of warning before a rush, before and in its rage.
const PACE: [f32; 2] = [4.4, 5.2];
const WAITS: [f32; 2] = [0.35, 0.2];
const AIMS_FOR: [f32; 2] = [0.75, 0.62];
const RUSH: f32 = 11.0;
const RUSHES_FAR: f32 = 10.0;
const RUSHES_IN_A_ROW: u32 = 3;
const STUCK_FOR: f32 = 2.0;
const OUT_OF_BREATH: f32 = 1.4;
const BLADE: f32 = 11.0;
const BLADE_FLIES: f32 = 8.5;
/// How far beside the place where it has thrown its blade it catches it.
const CATCHES_BESIDE: f32 = 5.0;
/// Seconds of warning, tiles and damage of the cut around itself, and closer than this it does it.
const CUT: (f32, f32, f32) = (0.8, 2.1, 20.0);
const CUTS_FROM: f32 = 2.8;
/// The same for a tree that falls: how far, and half as wide as this.
const FALLS: (f32, f32, f32) = (1.0, 4.6, 22.0);
const CROWN: f32 = 0.9;
/// The last moment of that, in which one sees the tree fall.
const TOPPLES: f32 = 0.35;
/// Tiles from a tree to itself and to whom it wants to hit.
const FINDS_TREES: f32 = 8.0;
const STEEL: Color = Color::srgb(1.5, 1.7, 1.9);
const WOOD: Color = Color::srgb_u8(156, 106, 67);
const EYES: Color = Color::srgb(1.8, 1.2, 0.4);

/// A tree that has been cut through, the way it falls and the seconds until it lies there.
#[derive(Component)]
pub(super) struct Falls(Vec2, f32);

type Tree = (Entity, IVec2, Pos);

pub(super) fn fight(
    mut arena: Arena,
    trees: Query<(Entity, &Rich, &Pos), Without<Stranger>>,
    mut bosses: Query<(
        Entity,
        &mut Stranger,
        &mut Pos,
        &mut Bout,
        Option<&mut Mind>,
    )>,
) {
    let dt = arena.dt();
    if dt == 0.0 || !arena.run.is_docked() {
        return;
    }
    for (entity, mut boss, mut pos, mut bout, mind) in &mut bosses {
        if boss.breed != Breed::Sawyer || boss.health() <= 0.0 {
            continue;
        }
        let Some(mut mind) = mind else {
            arena.commands.entity(entity).insert(Mind::default());
            continue;
        };
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        let mut standing: Vec<Tree> = trees
            .iter()
            .filter(|(_, tree, _)| tree.kind == RichKind::Tree)
            .filter_map(|(entity, tree, at)| Some((entity, tree.cell?, *at)))
            .collect();
        standing.sort_by(|a, b| by_place(&a.2, &b.2));
        let furious = usize::from(bout.phase > 0);
        bout.clock -= dt;
        let is_over = bout.clock <= 0.0;
        match bout.step {
            CIRCLES => {
                let Some(prey) = prey else {
                    // Then it wanders like any other.
                    continue;
                };
                let wanted = [RAGES, CALLS_AGAIN].map(|share| boss.health_share() < share);
                if wanted.get(usize::from(bout.phase)) == Some(&true) {
                    bout.phase += 1;
                    boss.tint = IS_FURIOUS;
                    let layer = Layer::NearSide;
                    spray(&mut arena.commands, &arena.art, *pos, layer, STEEL, 40);
                    ring(&mut arena.commands, &arena.art, *pos, layer, STEEL, 3.0);
                    arena.effects.jolt(6.0);
                    call(&mut arena, Breed::Stalker, pos.tile, Some(prey), EYES);
                }
                let around = (pos.tile - prey).normalize_or(Vec2::X);
                let side = if bout.count % 4 < 2 { 1.0 } else { -1.0 };
                let sees = arena.ground.is_clear(pos.tile, prey);
                let far = if sees { 5.0 } else { 0.0 };
                let goal = prey + Vec2::from_angle(0.6 * side).rotate(around) * far;
                boss.perform_as(Act::Walk, 0.1);
                boss.go_to(&arena.ground, &mut pos, goal, PACE[furious], dt);
                if !is_over || !sees {
                    continue;
                }
                bout.count += 1;
                mind.chain = 1;
                let way = (prey - pos.tile).normalize_or(Vec2::Y);
                let tree = beside_whom(&arena, &standing, pos.tile, prey);
                let end = rushes_to(&arena, &standing, pos.tile, prey);
                let room = u32::from(end.is_some());
                let moves = match pos.tile.distance(prey) < CUTS_FROM {
                    true => [(CUTS, 4), (AIMS, room), (THROWS, 1)],
                    false => [
                        (AIMS, 3 * room),
                        (THROWS, 2),
                        (SAWS, 3 * u32::from(tree.is_some())),
                    ],
                };
                match (mind.choose(&mut arena.run.rng, &moves), tree) {
                    (CUTS, _) => {
                        let (left, far, damage) = CUT;
                        mind.to = arena.ground.slide(pos.tile, way * 1.4, false);
                        arena.omen(mind.to, Reach::Circle(far), left, damage);
                        arena.sounds(Cue::Roars, pos.tile);
                        (bout.step, bout.clock) = (CUTS, left);
                    }
                    (SAWS, Some(tree)) => {
                        let toward = (prey - tree).normalize_or(Vec2::Y);
                        mind.to = tree - toward * 1.1;
                        bout.aim = tree;
                        (bout.step, bout.clock) = (GOES_TO_A_TREE, 1.6);
                    }
                    (THROWS, _) => throw(&mut arena, &pos, &mut bout, &mut mind, way),
                    _ => aim_rush(&mut arena, pos.tile, &mut bout, end.unwrap_or(prey)),
                }
                if matches!(bout.step, AIMS | THROWS) {
                    boss.facing = bout.aim - pos.tile;
                }
            }
            AIMS if is_over => bout.step = RUSHES,
            RUSHES => {
                let way = bout.aim - pos.tile;
                boss.perform_as(Act::Leap, 0.1);
                boss.slip(&arena.ground, &mut pos, way.clamp_length_max(RUSH * dt));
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
                if let Some(tree) = hit {
                    fell(&mut arena, *tree, toward);
                    (bout.step, bout.clock) = (STUCK, STUCK_FOR);
                    continue;
                }
                let goes_on = furious > 0 && mind.chain < RUSHES_IN_A_ROW;
                if let Some(prey) = prey.filter(|_| goes_on)
                    && let Some(end) = rushes_to(&arena, &standing, pos.tile, prey)
                {
                    aim_rush(&mut arena, pos.tile, &mut bout, end);
                    mind.chain += 1;
                    boss.facing = bout.aim - pos.tile;
                } else if furious > 0 {
                    (bout.step, bout.clock) = (RESTS, OUT_OF_BREATH);
                } else {
                    (bout.step, bout.clock) = (CIRCLES, WAITS[0]);
                }
            }
            THROWS if is_over => {
                let blades = blades(&arena, &bout, &mind, 0.0);
                (bout.step, bout.clock) = (CATCHES, seconds(&blades));
                for (out, _) in blades {
                    arena.hurl(out, STEEL);
                }
                arena.sounds(Cue::Swing, pos.tile);
            }
            AIMS | THROWS => draw_back(&arena, &mut boss, &mut pos, dt),
            CATCHES => {
                boss.perform_as(Act::Walk, 0.1);
                // It gets there together with the blade.
                let pace = pos.tile.distance(mind.to) / bout.clock.max(dt);
                boss.go_to(&arena.ground, &mut pos, mind.to, pace.min(6.0), dt);
                let blades = blades(&arena, &bout, &mind, 0.0);
                let since = seconds(&blades) - bout.clock;
                for (out, back) in blades {
                    if (since - dt..since).contains(&out.seconds()) {
                        arena.hurl(back, STEEL);
                    }
                }
                if is_over {
                    (bout.step, bout.clock) = (CIRCLES, WAITS[furious]);
                }
            }
            CUTS if !is_over => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
            }
            CUTS => {
                arena.sounds(Cue::Swing, pos.tile);
                let layer = Layer::NearSide;
                ring(&mut arena.commands, &arena.art, *pos, layer, STEEL, CUT.1);
                (bout.step, bout.clock) = (CIRCLES, WAITS[furious]);
            }
            GOES_TO_A_TREE => {
                boss.perform_as(Act::Walk, 0.1);
                boss.go_to(&arena.ground, &mut pos, mind.to, PACE[furious] + 1.5, dt);
                if !standing.iter().any(|it| it.2.tile == bout.aim) {
                    // Somebody else has cut it.
                    (bout.step, bout.clock) = (CIRCLES, 0.0);
                    continue;
                }
                if pos.tile.distance(mind.to) > 0.3 && !is_over {
                    continue;
                }
                // They may have gone somewhere else meanwhile, and so does the tree.
                let toward = prey.map_or(boss.facing, |prey| prey - bout.aim);
                boss.facing = toward.normalize_or(Vec2::Y);
                let (left, _, damage) = FALLS;
                arena.omen(bout.aim, under_it(boss.facing), left, damage);
                (bout.step, bout.clock) = (SAWS, left);
            }
            SAWS => {
                boss.perform_as(Act::Attack, 0.1);
                let at = Pos::at(bout.aim, 6.0);
                let bites = |clock: f32| (clock / 0.16).floor();
                if bites(bout.clock) != bites(bout.clock + dt) {
                    spray(
                        &mut arena.commands,
                        &arena.art,
                        at,
                        Layer::NearSide,
                        WOOD,
                        6,
                    );
                    arena.sounds(Cue::HitsWood, at.tile);
                }
                if bout.clock > TOPPLES {
                    continue;
                }
                if let Some(tree) = standing.iter().find(|it| it.2.tile == bout.aim) {
                    fell(&mut arena, *tree, boss.facing);
                }
                // Whoever has run around the tree gets it to fall on the one who cuts it.
                let is_under = under_it(boss.facing).holds(bout.aim, pos.tile);
                (bout.step, bout.clock) = match is_under {
                    true => (STUCK, STUCK_FOR),
                    false => (CIRCLES, WAITS[furious]),
                };
            }
            STUCK | RESTS if is_over => (bout.step, bout.clock) = (CIRCLES, WAITS[furious]),
            STUCK | RESTS => boss.perform_as(Act::Reel, 0.1),
            _ => boss.perform(0.1),
        }
    }
}

/// Where a tree lies once it has fallen that way.
fn under_it(way: Vec2) -> Reach {
    Reach::Lane {
        along: way * FALLS.1,
        half: CROWN,
    }
}

/// The closest tree that would fall on somebody who stands there.
fn beside_whom(arena: &Arena, trees: &[Tree], from: Vec2, prey: Vec2) -> Option<Vec2> {
    let trees = trees.iter().map(|(.., at)| at.tile).filter(|at| {
        let toward = prey - *at;
        let stands = *at - toward.normalize_or(Vec2::Y) * 1.1;
        at.distance(from) < FINDS_TREES
            && (1.0..FALLS.1 - 0.6).contains(&toward.length())
            && arena.ground.is_open(stands.floor().as_ivec2(), false)
    });
    trees.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}

/// Where the blade flies, and from there to where it is caught. In its rage it throws two, and between them
/// is room.
fn blades(arena: &Arena, bout: &Bout, mind: &Mind, starts_in: f32) -> Vec<(Sweep, Sweep)> {
    let from = mind.trail;
    let turns: &[f32] = [&[0.0][..], &[0.35, -0.35]][usize::from(bout.phase > 0)];
    let flies = turns.iter().map(|turn| {
        let far = from + Vec2::from_angle(*turn).rotate(bout.aim - from);
        let end = arena.ground.wall_between(from, far).unwrap_or(far);
        let out = Sweep {
            from,
            to: end,
            half: 0.65,
            starts_in,
            speed: BLADE,
            damage: 16.0,
        };
        let back = Sweep {
            from: end,
            to: mind.to,
            starts_in: starts_in + out.seconds(),
            ..out
        };
        (out, back)
    });
    flies.collect()
}

fn seconds(blades: &[(Sweep, Sweep)]) -> f32 {
    let each = blades
        .iter()
        .map(|(out, back)| out.seconds() + back.seconds());
    each.fold(0.0, f32::max)
}

/// How far a rush would get, unless there is no room for one.
fn rushes_to(arena: &Arena, trees: &[Tree], from: Vec2, prey: Vec2) -> Option<Vec2> {
    let trees: Vec<Vec2> = trees.iter().map(|(.., at)| at.tile).collect();
    let way = (prey - from).normalize_or(Vec2::Y);
    let (end, _) = run_out(&arena.ground, from, way, RUSHES_FAR, &trees);
    (end.distance(from) >= 2.0).then_some(end)
}

/// Marks the lane for it.
fn aim_rush(arena: &mut Arena, from: Vec2, bout: &mut Bout, end: Vec2) {
    let warns = AIMS_FOR[usize::from(bout.phase > 0)];
    arena.sweep(Sweep {
        from,
        to: end + (end - from).normalize_or_zero() * 0.4,
        half: 0.8,
        starts_in: warns,
        speed: RUSH,
        damage: 20.0,
    });
    arena.sounds(Cue::Roars, from);
    (bout.step, bout.clock, bout.aim) = (AIMS, warns, end);
}

/// Marks both lanes of the blade, there and to the side where it runs to catch it.
fn throw(arena: &mut Arena, pos: &Pos, bout: &mut Bout, mind: &mut Mind, way: Vec2) {
    let side = if arena.run.rng.bool() {
        way.perp()
    } else {
        -way.perp()
    };
    let beside =
        [side, -side].map(|side| arena.ground.slide(pos.tile, side * CATCHES_BESIDE, false));
    let is_far = beside[0].distance(pos.tile) >= beside[1].distance(pos.tile) - 0.5;
    mind.to = beside[usize::from(!is_far)];
    mind.trail = pos.tile;
    bout.aim = pos.tile + way * BLADE_FLIES;
    let warns = AIMS_FOR[usize::from(bout.phase > 0)];
    for (out, back) in blades(arena, bout, mind, warns) {
        arena.sweep(out);
        arena.sweep(back);
    }
    (bout.step, bout.clock) = (THROWS, warns);
}

/// Leaves the stump, and lets the tree fall that way.
fn fell(arena: &mut Arena, (tree, cell, at): Tree, way: Vec2) {
    let stump = arena.art.sprite(Look::Stump);
    arena.commands.spawn((
        crate::InRun,
        crate::stops::AtStop,
        stump,
        at,
        Layer::NearSide,
    ));
    arena
        .commands
        .entity(tree)
        .remove::<(Rich, crate::loot::Trembles, Hides)>()
        .insert((Falls(way, TOPPLES), Transform::default()));
    arena.ground.unblock(cell);
    let layer = Layer::NearSide;
    spray(&mut arena.commands, &arena.art, at, layer, WOOD, 30);
    arena.sounds(Cue::Breaks, at.tile);
}

/// Trees fall faster and faster, and then the snow flies.
pub(super) fn topple(
    mut arena: Arena,
    mut trees: Query<(Entity, &mut Falls, &Pos, &mut Transform)>,
) {
    let dt = arena.dt();
    let mut down = Vec::new();
    for (entity, mut it, at, mut turned) in &mut trees {
        it.1 -= dt;
        let gone = 1.0 - (it.1 / TOPPLES).max(0.0);
        let upright = std::f32::consts::FRAC_PI_2;
        let lies = project(it.0, 0.0).to_angle();
        // The short way round, from upright to where it points.
        let turn = Vec2::from_angle(lies - upright).to_angle();
        turned.rotation = Quat::from_rotation_z(turn * gone * gone);
        if it.1 <= 0.0 {
            arena.commands.entity(entity).despawn();
            down.push((*at, it.0));
        }
    }
    down.sort_by(|a, b| by_place(&a.0, &b.0));
    let snow = Color::srgb(0.8, 0.86, 0.92);
    for (at, way) in down {
        arena.effects.jolt(5.0);
        arena.sounds(Cue::Lands, at.tile);
        for along in [0.8, 1.8, 2.8, 3.8] {
            let there = Pos::at(at.tile + way * along, 0.0);
            let layer = Layer::NearSide;
            chunks(&mut arena.commands, &arena.art, there, layer, WOOD, 5);
            spray(&mut arena.commands, &arena.art, there, layer, snow, 10);
        }
    }
}
