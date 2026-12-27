//! `Breed::Stalker`. As long as somebody looks at it, it goes around them behind the trees, towards their
//! back. Once nobody does, it comes, as fast as whoever runs away.

use bevy::prelude::*;

use crate::{
    art::creatures::Act,
    ground::Ground,
    iso::Pos,
    loot::{Rich, RichKind},
    player::Player,
    run::Run,
    strangers::{Breed, LOSES_SIGHT, Stranger},
};

/// How far away it goes around, and how fast.
const CIRCLES_AT: f32 = 6.0;
const CIRCLES: f32 = 3.2;
/// Closer than this it does not care any more who looks.
const CORNERED: f32 = 2.6;
/// The cosine of the angle in which somebody sees it.
const SEES: f32 = 0.45;
/// A tree this close to its way is worth a step aside.
const HIDES_WITHIN: f32 = 2.2;

pub(super) fn act(
    time: Res<Time>,
    ground: Res<Ground>,
    run: Res<Run>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    trees: Query<(&Rich, &Pos), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &mut Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || !run.is_docked() {
        return;
    }
    let mut people: Vec<(usize, Vec2, Vec2)> = players
        .iter()
        .filter(|(player, _)| {
            let person = run.person(player.who);
            !player.aboard && person.is_some_and(|person| person.fallen.is_none())
        })
        .map(|(player, at)| (player.who, at.tile, player.facing))
        .collect();
    people.sort_by_key(|(who, ..)| *who);
    for (mut other, mut pos) in &mut strangers {
        let is_free = other.is_on_its_way() && !other.aboard && !other.is_a_visitor();
        if other.breed != Breed::Stalker || !is_free {
            continue;
        }
        let here = pos.tile;
        let sees_it = |&&(_, at, facing): &&(usize, Vec2, Vec2)| {
            let away = here - at;
            (CORNERED..LOSES_SIGHT).contains(&away.length())
                && away.normalize_or_zero().dot(facing.normalize_or_zero()) > SEES
                && ground.is_clear(at, here)
        };
        let far = |at: Vec2| at.distance(here);
        let watcher = people
            .iter()
            .filter(sees_it)
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        let is_cornered = people.iter().any(|(_, at, _)| far(*at) < CORNERED);
        let Some(&(_, at, facing)) = watcher.filter(|_| !is_cornered) else {
            continue;
        };
        // Around to the back, on the side on which it is already.
        let away = (here - at).normalize_or(Vec2::X);
        let side = if facing.perp_dot(away) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let goal = at + Vec2::from_angle(0.6 * side).rotate(away) * CIRCLES_AT;
        let hidden = trees
            .iter()
            .filter(|(tree, _)| tree.kind == RichKind::Tree)
            .map(|(_, tree)| tree.tile + (tree.tile - at).normalize_or_zero())
            .filter(|place| place.distance(goal) < HIDES_WITHIN)
            .filter(|place| ground.is_open(place.floor().as_ivec2(), false))
            .min_by(|a, b| {
                let away = |place: &Vec2| place.distance_squared(goal);
                let order = away(a).total_cmp(&away(b));
                order.then(a.x.total_cmp(&b.x)).then(a.y.total_cmp(&b.y))
            });
        other.perform_as(Act::Walk, 0.05);
        other.go_to(&ground, &mut pos, hidden.unwrap_or(goal), CIRCLES, dt);
    }
}
