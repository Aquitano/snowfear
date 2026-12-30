//! `Breed::Stalker`. As long as somebody looks at it, it goes around them behind the trees, towards their
//! back. Once nobody does, it comes, as fast as whoever runs away.

use bevy::prelude::*;

use crate::{
    art::creatures::Act,
    flare::Shunned,
    ground::Ground,
    iso::{Pos, by_place},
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
/// The same once it goes around, and the seconds for which it sticks to that or to coming. At a corner or
/// at the edge of a look it would change its mind in every other step.
const STILL_SEES: f32 = 0.2;
const STICKS_TO_IT: f32 = 0.6;
/// So close to the place it goes to, it looks for the next one, and so far whoever it goes around has to
/// move for that.
const ARRIVED: f32 = 1.0;
const MOVED_ON: f32 = 1.5;
/// A tree this close to its way is worth a step aside.
const HIDES_WITHIN: f32 = 2.2;

/// What it has made up its mind to do.
#[derive(Component, Default)]
pub struct Prowl {
    goes_around: bool,
    /// On which side, 1 or -1. A way around a wall can lead past the eyes of whoever looks.
    side: f32,
    /// Where it goes meanwhile, and where whoever it goes around stood when it chose that.
    goal: Vec2,
    chosen_at: Vec2,
    /// Seconds until it thinks again.
    left: f32,
}

pub(super) fn act(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    run: Res<Run>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    trees: Query<(&Rich, &Pos), Without<Stranger>>,
    lights: Query<(&Pos, &Shunned), Without<Stranger>>,
    mut strangers: Query<(Entity, &mut Stranger, &mut Pos, Option<&mut Prowl>)>,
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
    let mut lights: Vec<(Pos, f32)> = lights.iter().map(|(at, it)| (*at, it.0)).collect();
    lights.sort_by(|a, b| by_place(&a.0, &b.0));
    for (entity, mut other, mut pos, prowl) in &mut strangers {
        let is_free = other.is_on_its_way() && !other.aboard && !other.is_a_visitor();
        if other.breed != Breed::Stalker || !is_free {
            continue;
        }
        let Some(mut prowl) = prowl else {
            commands.entity(entity).insert(Prowl::default());
            continue;
        };
        let here = pos.tile;
        let goes_around = prowl.goes_around;
        let sees_it = |&&(_, at, facing): &&(usize, Vec2, Vec2)| {
            let away = here - at;
            (CORNERED..LOSES_SIGHT).contains(&away.length())
                && away.normalize_or_zero().dot(facing.normalize_or_zero())
                    > if goes_around { STILL_SEES } else { SEES }
                && (goes_around || ground.is_clear(at, here))
        };
        let far = |at: Vec2| at.distance(here);
        let watcher = people
            .iter()
            .filter(sees_it)
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        let is_cornered = people.iter().any(|(_, at, _)| far(*at) < CORNERED);
        prowl.left -= dt;
        if is_cornered {
            *prowl = Prowl::default();
            continue;
        }
        if prowl.left <= 0.0 {
            prowl.left = STICKS_TO_IT;
            prowl.goes_around = watcher.is_some();
            if let Some(&(_, at, facing)) = watcher {
                if !goes_around {
                    let is_left = facing.perp_dot(here - at) < 0.0;
                    prowl.side = if is_left { -1.0 } else { 1.0 };
                }
                // It goes on to where it wanted to. Seen from half the way around a wall, the next place
                // could lie behind it, and it would walk to and fro.
                let is_old = !goes_around || here.distance(prowl.goal) < ARRIVED;
                if is_old || at.distance(prowl.chosen_at) > MOVED_ON {
                    prowl.goal = around(here, at, prowl.side, &ground, &trees);
                    prowl.chosen_at = at;
                }
            }
        }
        if prowl.goes_around {
            let goal = prowl.goal;
            let gone = other.go_in_the_dark(&ground, &lights, &mut pos, goal, CIRCLES, dt);
            let act = if gone > 0.0 { Act::Walk } else { Act::Idle };
            other.perform_as(act, 0.05);
            if gone == 0.0
                && let Some(&(_, at, _)) = watcher
            {
                other.facing = at - here;
            }
        }
    }
}

/// Around to the back of whoever looks from there.
fn around(
    here: Vec2,
    at: Vec2,
    side: f32,
    ground: &Ground,
    trees: &Query<(&Rich, &Pos), Without<Stranger>>,
) -> Vec2 {
    let away = (here - at).normalize_or(Vec2::X);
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
    hidden.unwrap_or(goal)
}
