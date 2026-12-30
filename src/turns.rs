//! Several players in a game whose rules know only one. Whatever belongs to a player alone lies in its
//! usual place while it is their turn: the person in `Run::me`, and `Controls`, `Menu`, `Aim` and
//! `Feeding` as resources. A rule for one player runs once for each of them, and meanwhile the others
//! are `Away`, so a `Single<&Player>` finds the right one. Everything else runs once and has to ask
//! for all of them.

use std::mem::{swap, take};

use bevy::{
    ecs::{
        schedule::{InternedScheduleLabel, ScheduleConfigs, ScheduleLabel, SingleThreadedExecutor},
        system::ScheduleSystem,
    },
    prelude::*,
};

use crate::{
    controls::Controls,
    effects::{Effects, Gain, Say},
    feed::Feeding,
    iso::Pos,
    menu::Menu,
    mouse::Aim,
    party::Party,
    player::Player,
    run::{Run, SEATS},
    sound::{By, Cue, CueAt},
};

/// The player whose turn it is not. No query finds them, unless it says `Allow<Away>`.
pub use bevy::ecs::entity_disabling::Disabled as Away;

/// What a player has in the places that somebody else is using.
#[derive(Default)]
pub struct Place {
    pub controls: Controls,
    pub menu: Menu,
    aim: Aim,
    feeding: Feeding,
}

/// One for each seat. That of whoever is on turn means nothing, since their things lie in the usual
/// places.
#[derive(Resource, Default)]
pub struct Others {
    turn: usize,
    places: [Place; SEATS],
}

impl Others {
    /// Of everybody who plays but whoever is on turn.
    pub fn of<'a>(&'a self, run: &Run) -> impl Iterator<Item = &'a Place> + use<'a> {
        let others = run.taken().filter(|who| *who != self.turn);
        others.map(|who| &self.places[who])
    }

    /// Of every seat, taken or not.
    pub fn all(&mut self) -> impl Iterator<Item = &mut Place> {
        self.places.iter_mut()
    }
}

impl Place {
    /// A new round begins. The keys may still be down.
    pub fn forget(&mut self) {
        *self = Self {
            controls: std::mem::take(&mut self.controls),
            ..default()
        };
    }
}

/// The rules of one part of a step for one of the seats. Each has their own, so that each has their
/// own `Local`s too.
#[derive(ScheduleLabel, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Turn(&'static str, usize);

pub fn is_a_turn(label: InternedScheduleLabel) -> bool {
    format!("{label:?}").starts_with("Turn(")
}

/// Lets these rules run once for each player, one after the other.
pub fn each(
    app: &mut App,
    part: &'static str,
    rules: impl Fn() -> ScheduleConfigs<ScheduleSystem>,
) -> impl Fn(&mut World, &mut QueryState<(Entity, &Player)>) + Send + Sync + 'static {
    for who in 0..SEATS {
        let mut schedule = Schedule::new(Turn(part, who));
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems(rules());
        app.add_schedule(schedule);
    }
    move |world: &mut World, people: &mut QueryState<(Entity, &Player)>| {
        take_turns(world, people, part);
    }
}

fn take_turns(world: &mut World, people: &mut QueryState<(Entity, &Player)>, part: &'static str) {
    if world.resource::<Run>().players() == 1 {
        world.run_schedule(Turn(part, 0));
        return;
    }
    let here = world.resource::<Party>().me;
    let people: Vec<(Entity, usize)> = people
        .iter(world)
        .map(|(entity, player)| (entity, player.who))
        .collect();
    let taken = world.resource::<Run>().taken();
    // Sending somebody away and calling them back takes time, so everybody stays away between their turns.
    let mut there = vec![true; people.len()];
    let mut call = |world: &mut World, wanted: Option<usize>| {
        for ((entity, who), is_there) in people.iter().zip(&mut there) {
            let is_wanted = wanted.is_none_or(|wanted| wanted == *who);
            if *is_there && !is_wanted {
                world.entity_mut(*entity).insert(Away);
            } else if !*is_there && is_wanted {
                world.entity_mut(*entity).remove::<Away>();
            }
            *is_there = is_wanted;
        }
    };
    for who in taken {
        sit_down(world, who);
        call(world, Some(who));
        if who == here {
            world.run_schedule(Turn(part, who));
        } else {
            let entity = people.iter().find(|(_, other)| *other == who);
            let entity = entity.map(|(entity, _)| *entity);
            from_afar(world, entity, |world| world.run_schedule(Turn(part, who)));
        }
    }
    call(world, None);
    sit_down(world, 0);
}

/// Puts everything that belongs to this player into the usual places. Between two steps that is the
/// one at this computer, and in a step whoever is on turn.
pub fn sit_down(world: &mut World, who: usize) {
    world.resource_mut::<Run>().turn_to(who);
    world.resource_scope(|world, mut others: Mut<Others>| {
        if others.turn == who {
            return;
        }
        let others = &mut *others;
        let before = std::mem::replace(&mut others.turn, who);
        // First everything back to where it belongs, and then out with the next.
        for seat in [before, who] {
            let place = &mut others.places[seat];
            swap(&mut *world.resource_mut(), &mut place.controls);
            swap(&mut *world.resource_mut(), &mut place.menu);
            swap(&mut *world.resource_mut(), &mut place.aim);
            swap(&mut *world.resource_mut(), &mut place.feeding);
        }
    });
}

/// What somebody else does is not said here, does not shake the picture here, and sounds from where
/// they are.
fn from_afar(world: &mut World, who: Option<Entity>, happens: impl FnOnce(&mut World)) {
    let (jolt, kick) = {
        let effects = world.resource::<Effects>();
        (effects.jolt, effects.kick)
    };
    let said = take(&mut *world.resource_mut::<Messages<Say>>());
    let gained = take(&mut *world.resource_mut::<Messages<Gain>>());
    let heard = take(&mut *world.resource_mut::<Messages<By>>());
    happens(world);
    *world.resource_mut::<Messages<Say>>() = said;
    *world.resource_mut::<Messages<Gain>>() = gained;
    let theirs = std::mem::replace(&mut *world.resource_mut::<Messages<By>>(), heard);
    let mut effects = world.resource_mut::<Effects>();
    (effects.jolt, effects.kick) = (jolt, kick);
    let Some(tile) = who.and_then(|who| world.get::<Pos>(who)).map(|at| at.tile) else {
        return;
    };
    let mut elsewhere = world.resource_mut::<Messages<CueAt>>();
    for By(cue, _) in theirs.iter_current_update_messages() {
        // Nobody hears somebody else turn a page, or the alarm of somebody else's needle.
        let is_their_own = matches!(
            cue,
            Cue::MenuOpen
                | Cue::MenuClose
                | Cue::MenuMove
                | Cue::MenuConfirm
                | Cue::MenuRefuse
                | Cue::NeedleFalls
        );
        if is_their_own {
            continue;
        }
        elsewhere.write(CueAt { cue: *cue, tile });
    }
}
