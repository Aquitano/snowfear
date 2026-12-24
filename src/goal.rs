//! The one thing to do next, and where.

use crate::{
    interact::Action,
    learn::Recipe,
    run::{Journey, Run, Socket},
    train::{CARS, Kind},
};

#[derive(Default, PartialEq, Debug)]
pub struct Goal {
    pub line: String,
    /// Marked on the first trips.
    pub place: Option<Action>,
}

/// What something unfinished still takes, in words.
pub fn missing(run: &Run, socket: Socket) -> Option<String> {
    let (cost, paid) = run.project(socket)?;
    Some(match (cost.wood - paid.wood, cost.scrap - paid.scrap) {
        (wood, 0) => format!("{wood} wood"),
        (0, scrap) => format!("{scrap} scrap"),
        (wood, scrap) => format!("{wood} wood, {scrap} scrap"),
    })
}

pub fn goal(run: &Run, aboard: bool) -> Goal {
    let to = |line: &str, place: Action| Goal {
        line: line.into(),
        place: (run.trips < 3).then_some(place),
    };
    let only = |line: String| Goal { line, place: None };
    if run.is_lied_to {
        return only("Turn around.".into());
    }
    if run.rival.phase.is_some() {
        return match (run.rival.is_beside(), aboard) {
            (true, false) if run.rival.is_last() => only("Kill him.".into()),
            (true, false) => Goal {
                line: "Cut the last car loose. Then jump back.".into(),
                place: Some(Action::Coupling),
            },
            (true, true) if run.rival.is_last() => only("He is over there. Kill him.".into()),
            (true, true) => to("Hold them off, or jump over.", Action::StepOut),
            _ => only("Get ready.".into()),
        };
    }
    if aboard && run.me.is_wounded {
        return Goal {
            line: "You bleed. Hold E at the stove.".into(),
            place: Some(Action::Stove),
        };
    }
    let unfinished = run
        .belongings
        .iter()
        .find(|thing| !thing.is_built())
        .map(|thing| (thing.kind.make().name, Socket::Thing(thing.id)))
        .or_else(|| {
            [Kind::Workbench, Kind::Stand]
                .into_iter()
                .find_map(|bench| {
                    let job = run.job(bench)?;
                    Some((job.recipe.name(), Socket::Job(bench)))
                })
        })
        .and_then(|(name, socket)| Some((name.to_lowercase(), missing(run, socket)?)));
    if !aboard {
        return match unfinished {
            _ if run.rival.is_here => to("Get aboard.", Action::Board),
            _ if run.is_bag_full() => to("Bag full. Take it home.", Action::Board),
            Some((name, missing)) => only(format!("For the {name}: {missing}.")),
            None if run.trips == 0 => {
                only("Hit heaps, trees and crates. Bring coal and wood.".into())
            }
            None => Goal::default(),
        };
    }
    let is_docked = matches!(run.journey, Journey::Docked(_));
    match unfinished {
        _ if run.heat < 14.0 && run.coal > 0 => {
            to("The fire is dying. Throw coal in.", Action::Stove)
        }
        _ if run.trips == 0 && !is_docked => to("Click the stove to throw coal in.", Action::Stove),
        Some((name, missing)) => only(format!("Click the {name}: {missing}.")),
        _ if !run.unpacked.is_empty() => only("Put up what you found. Press B.".into()),
        _ if run.belongings.len() == 1 && run.wood + run.scrap > 0 => {
            only("Draw a workbench. Press B.".into())
        }
        _ if is_docked && run.trips == 0 && run.wood == 0 => to("Go outside.", Action::StepOut),
        _ if run.has_built(Kind::Workbench) && !run.has_made(Recipe::Nailer) => {
            to("Make a gun at the workbench.", Action::Bench)
        }
        _ if run.plans.contains(&Kind::Press) && !run.has_built(Kind::Press) => {
            only("Draw a round press. Press B.".into())
        }
        _ if run.plans.contains(&Kind::Stand) && !run.has_built(Kind::Stand) => {
            only("Draw a gun stand. Press B.".into())
        }
        _ if is_docked => to("Choose the next stop.", Action::RouteTable),
        _ if run.cars_open < CARS => {
            let missing = missing(run, Socket::Door).unwrap_or_default();
            only(format!("Open car {}: {missing}.", run.cars_open + 1))
        }
        _ => only(match run.rival.cars {
            1 => "Stop the train behind you.".into(),
            cars => format!("Stop the train behind you. {cars} cars left."),
        }),
    }
}
