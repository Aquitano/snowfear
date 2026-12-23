//! The one thing to do next, and where.

use crate::{
    interact::Action,
    run::{Destination, Journey, Run},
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
    match run.journey {
        _ if !aboard && person.is_bag_full() => to("Bag full. Return to the train.", Action::Board),
        _ if !aboard && run.trips >= 2 => Goal::default(),
        _ if !aboard && person.bag.is_empty() && is_new && run.is_together() => {
            only("Find coal and scrap. Use the sledge together.")
        }
        _ if !aboard && person.bag.is_empty() => only("Find coal and scrap."),
        _ if !aboard => to("Return to the train.", Action::Board),
        Journey::Docked(_) if is_new => to(
            "Go outside. Coal feeds the train. Scrap repairs it.",
            Action::StepOut,
        ),
        Journey::Docked(_) => to("Go outside.", Action::StepOut),
        Journey::Leg { .. } if is_new => only("Look around."),
        _ if run.cars_open == 1 && run.scrap >= run.heating_scrap() => to(
            &format!("Repair heating. {} scrap.", run.heating_scrap()),
            Action::CarDoor(1),
        ),
        Journey::Leg { .. } => Goal::default(),
        Journey::Rolling if is_new => to("Set a route.", Action::RouteTable),
        Journey::Rolling if run.cars_open == 1 => to(
            &format!(
                "Find scrap. Heating costs {}. You have {}.",
                run.heating_scrap(),
                run.scrap
            ),
            Action::RouteTable,
        ),
        Journey::Rolling if run.cars_open == 2 && !run.has_key => only("Find the car 3 key."),
        Journey::Rolling if run.cars_open == 2 => only("Open car 3."),
        Journey::Rolling if !run.plough => {
            only(&format!("Repair plough. {} scrap.", run.plough_scrap()))
        }
        Journey::Rolling => only(&format!(
            "Cross the Gap. {} coal.",
            run.coal_cost(Destination::Gap)
        )),
    }
}
