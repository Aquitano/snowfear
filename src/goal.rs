//! The one thing to do next, and where.

use crate::{
    interact::Action,
    run::{Destination, Journey, Run},
    train::{CARS, Kind},
};

#[derive(Default, PartialEq, Debug)]
pub struct Goal {
    pub line: String,
    /// Marked on the first trips.
    pub place: Option<Action>,
}

pub fn goal(run: &Run, who: usize, aboard: bool) -> Goal {
    let person = &run.crew[who];
    let to = |line: &str, place: Action| Goal {
        line: line.into(),
        place: (run.trips < 2).then_some(place),
    };
    let only = |line: &str| Goal {
        line: line.into(),
        place: None,
    };
    let is_new = run.trips == 0;
    let has = |kind: Kind| run.belongings.iter().any(|thing| thing.kind == kind);
    match run.journey {
        _ if aboard && person.is_wounded => Goal {
            line: "You're bleeding. Burn it shut at the stove.".into(),
            place: Some(Action::Stove),
        },
        _ if !aboard && person.is_wounded => only("You're bleeding. Get to a fire."),
        Journey::Docked(_) if run.is_stranded(&person.bag) => {
            only("Not enough coal to leave. Find some.")
        }
        _ if !aboard && person.is_bag_full() => to("Bag full. Return to the train.", Action::Board),
        _ if !aboard && run.trips >= 2 => Goal::default(),
        _ if !aboard && person.bag.is_empty() => only("Find wood and coal."),
        _ if !aboard => to("Return to the train.", Action::Board),
        Journey::Docked(_) if is_new => to("Go outside. Find wood and coal.", Action::StepOut),
        Journey::Docked(_) => to("Go outside.", Action::StepOut),
        _ if !run.unpacked.is_empty() => only("Put up what you found. Press B."),
        _ if !has(Kind::Bunk) && run.wood >= Kind::Bunk.make().cost.wood => {
            only("Build a bunk. Press B.")
        }
        _ if !has(Kind::Stool) && run.wood >= Kind::Stool.make().cost.wood => {
            only("Build a stool. Press B.")
        }
        Journey::Rolling if is_new => to("Set a route.", Action::RouteTable),
        _ if !has(Kind::Bunk) => only("A bunk takes 4 wood."),
        _ if (1..run.cars_open).any(|car| !run.is_heated(car)) => {
            let scrap = Kind::Stove.make().cost.scrap;
            only(&format!(
                "Too cold back there. A stove takes {scrap} scrap."
            ))
        }
        _ if run.cars_open < CARS => {
            let left = run.door_still_takes();
            let car = run.cars_open + 1;
            only(&match (left.wood, left.scrap) {
                (wood, 0) => format!("Open car {car}. {wood} wood to go."),
                (0, scrap) => format!("Open car {car}. {scrap} scrap to go."),
                (wood, scrap) => format!("Open car {car}. {wood} wood, {scrap} scrap to go."),
            })
        }
        _ if !run.plough => only(&format!("Repair the plough. {} scrap.", run.plough_scrap())),
        _ => only(&format!(
            "Cross the Gap. {} coal.",
            run.coal_cost(Destination::Gap)
        )),
    }
}
