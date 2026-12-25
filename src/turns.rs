//! Two players in a game whose rules know only one. Whatever belongs to a player alone lies in its
//! usual place while it is their turn: the person in `Run::me`, and `Controls`, `Menu`, `Aim` and
//! `Feeding` as resources. A rule for one player runs once for each of them, and meanwhile the other
//! one is `Away`, so a `Single<&Player>` finds the right one. Everything else runs once and has to
//! ask for both.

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
    run::Run,
    sound::{By, Cue, CueAt},
};

/// The player whose turn it is not. No query finds them, unless it says `Allow<Away>`.
pub use bevy::ecs::entity_disabling::Disabled as Away;

/// What the one who is not on turn has in the places that the other one is using.
#[derive(Resource, Default)]
pub struct Other {
    /// Whose things lie in the usual places.
    turn: usize,
    pub controls: Controls,
    pub menu: Menu,
    aim: Aim,
    feeding: Feeding,
}

impl Other {
    /// A new round begins. The keys may still be down.
    pub fn forget(&mut self) {
        self.menu = Menu::default();
        self.aim = Aim::default();
        self.feeding = Feeding::default();
    }
}

/// The rules of one part of a step for one of the players. Each has their own, so that each has their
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
) -> impl Fn(&mut World) + Send + Sync + 'static {
    for who in 0..2 {
        let mut schedule = Schedule::new(Turn(part, who));
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems(rules());
        app.add_schedule(schedule);
    }
    move |world| take_turns(world, part)
}

fn take_turns(world: &mut World, part: &'static str) {
    if world.resource::<Run>().players() == 1 {
        world.run_schedule(Turn(part, 0));
        return;
    }
    let here = world.resource::<Party>().me;
    let mut people = world.query::<(Entity, &Player)>();
    let people: Vec<(Entity, usize)> = people
        .iter(world)
        .map(|(entity, player)| (entity, player.who))
        .collect();
    for who in 0..2 {
        sit_down(world, who);
        let other = people.iter().find(|(_, other)| *other != who);
        if let Some((other, _)) = other {
            world.entity_mut(*other).insert(Away);
        }
        if who == here {
            world.run_schedule(Turn(part, who));
        } else {
            from_afar(world, |world| world.run_schedule(Turn(part, who)));
        }
        if let Some((other, _)) = other {
            world.entity_mut(*other).remove::<Away>();
        }
    }
    sit_down(world, 0);
}

/// Puts everything that belongs to this player into the usual places. Between two steps that is the
/// one at this computer, and in a step whoever is on turn.
pub fn sit_down(world: &mut World, who: usize) {
    world.resource_mut::<Run>().turn_to(who);
    world.resource_scope(|world, mut other: Mut<Other>| {
        if other.turn == who {
            return;
        }
        let other = &mut *other;
        other.turn = who;
        swap(&mut *world.resource_mut(), &mut other.controls);
        swap(&mut *world.resource_mut(), &mut other.menu);
        swap(&mut *world.resource_mut(), &mut other.aim);
        swap(&mut *world.resource_mut(), &mut other.feeding);
    });
}

/// What somebody else does is not said here, does not shake the picture here, and sounds from where
/// they are.
fn from_afar(world: &mut World, happens: impl FnOnce(&mut World)) {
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
    let mut people = world.query_filtered::<&Pos, With<Player>>();
    let Some(tile) = people.iter(world).next().map(|at| at.tile) else {
        return;
    };
    let mut elsewhere = world.resource_mut::<Messages<CueAt>>();
    for By(cue, _) in theirs.iter_current_update_messages() {
        // Nobody hears somebody else turn a page.
        let is_a_page = matches!(
            cue,
            Cue::MenuOpen | Cue::MenuClose | Cue::MenuMove | Cue::MenuConfirm | Cue::MenuRefuse
        );
        if is_a_page {
            continue;
        }
        elsewhere.write(CueAt { cue: *cue, tile });
    }
}
