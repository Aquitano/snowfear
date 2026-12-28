//! How the crew learns what to do next without being told. At first there is only the world itself.
//! Whoever does not get on finds that something out there draws the eye, then reads a line, and at last
//! gets an arrow. A stop takes part in it by naming its next goal in `goal`.

use bevy::prelude::*;

use crate::{
    art::Art,
    effects::{Say, flash, ring},
    expedition::{Device, discovery},
    interact::Action,
    iso::{Layer, Pos},
    pit::{Handle, Track},
    player::Player,
    run::{Journey, Run},
    sound::{Cue, CueAt},
    station::Works,
    stops::Stop,
};

/// Seconds without any progress after which each hint comes.
const DRAWS_THE_EYE_AFTER: f32 = 35.0;
const SAYS_IT_AFTER: f32 = 65.0;
const POINTS_AFTER: f32 = 95.0;
/// Seconds between two flashes at the place.
const FLASHES_EVERY: f32 = 6.0;
/// Nobody has to see to a district. Only somebody within so many tiles of its next step looks for it.
const LOOKS_WITHIN: f32 = 22.0;

/// What the crew should do next.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Goal {
    /// The place, which is where this can be done.
    at: Action,
    line: &'static str,
    /// Changes with everything that brings the crew further here, even if the place stays the same.
    progress: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Hint {
    /// Nothing but what stands there.
    World,
    /// It flashes now and then.
    DrawsTheEye,
    Line,
    Arrow,
}

/// Is part of the run, so that all of them are stuck at the same moment.
#[derive(Clone, Copy, Default, Debug)]
pub struct Hints {
    seen: Option<Goal>,
    /// Seconds since the last progress.
    stuck_for: f32,
}

/// What there is to do next where the train stands.
fn goal(run: &Run) -> Option<Goal> {
    let Journey::Docked(stop) = run.journey else {
        return None;
    };
    let found = &run.expedition;
    let (at, line) = if stop == Stop::Station {
        let works = run.station.objective()?;
        let line = match works {
            Works::Wheel => "Find the gate wheel in the hut by the rails.",
            Works::Door(_) => "The wheel fits the south gate.",
            Works::Engine => "The turbine wants coal.",
            Works::Core => "The core is in the big hall.",
            // By then everybody has other things to do.
            _ => return None,
        };
        (Action::Works(works), line)
    } else if Handle::Drill.available(run) {
        let line = "The drill lies past the broken boards.";
        (Action::Pit(Handle::Drill), line)
    } else if Handle::Steam(Track::Spur).available(run) {
        let line = "The cart needs steam. Look for a red valve.";
        (Action::Pit(Handle::Steam(Track::Spur)), line)
    } else if found.discovered && !found.active {
        (Action::Device(Device::Control), discovery(stop))
    } else if found.active && !found.opened {
        let line = "Something came open over there. Look for a golden case.";
        (Action::Device(Device::Cache), line)
    } else {
        return None;
    };
    let progress = run.station.progress();
    Some(Goal { at, line, progress })
}

impl Run {
    pub fn hint(&self) -> Hint {
        match self.hints.stuck_for {
            POINTS_AFTER.. => Hint::Arrow,
            SAYS_IT_AFTER.. => Hint::Line,
            DRAWS_THE_EYE_AFTER.. => Hint::DrawsTheEye,
            _ => Hint::World,
        }
    }

    /// Where the arrow of the hints points.
    pub fn hinted(&self) -> Option<Action> {
        let goal = self.hints.seen.filter(|_| self.hint() == Hint::Arrow);
        goal.map(|goal| goal.at)
    }
}

pub fn watch(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    places: Query<(&Action, &Pos)>,
    players: Query<(&Player, &Pos)>,
) {
    let goal = goal(&run);
    if goal != run.hints.seen {
        run.hints = Hints {
            seen: goal,
            stuck_for: 0.0,
        };
    }
    let Some(goal) = goal else {
        return;
    };
    let Some((_, at)) = places.iter().find(|(action, _)| **action == goal.at) else {
        return;
    };
    let is_looked_for = players.iter().any(|(player, place)| {
        let is_near = place.tile.distance(at.tile) < LOOKS_WITHIN;
        !player.aboard && (is_near || matches!(goal.at, Action::Works(_)))
    });
    if !is_looked_for {
        return;
    }
    let before = (run.hint(), run.hints.stuck_for);
    run.hints.stuck_for += time.delta_secs();
    let now = (run.hint(), run.hints.stuck_for);
    let flashes = |stuck_for: f32| ((stuck_for - DRAWS_THE_EYE_AFTER) / FLASHES_EVERY).floor();
    if now.0 >= Hint::DrawsTheEye && flashes(before.1) != flashes(now.1) {
        let lamp = Pos::new(at.tile.x, at.tile.y, 20.0);
        flash(
            &mut commands,
            lamp,
            Vec3::new(1.0, 0.78, 0.4),
            120.0,
            1.5,
            0.9,
        );
        let color = Color::srgb(1.0, 0.8, 0.45);
        ring(&mut commands, &art, lamp, Layer::NearSide, color, 2.2);
        cues.write(Cue::LampsCatch.at(at.tile));
    }
    if before.0 < Hint::Line && now.0 >= Hint::Line {
        say.write(Say::new(goal.line));
    }
}
