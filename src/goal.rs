//! The one thing to do next, and where.

use crate::{
    interact::Action,
    run::{CROSSING_COAL, HEATING_SCRAP, Journey, PLOUGH_SCRAP, Run},
};

#[derive(Default, PartialEq, Debug)]
pub struct Goal {
    pub line: String,
    /// Marked on the first trips.
    pub place: Option<Action>,
}

pub fn goal(run: &Run, aboard: bool) -> Goal {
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
        _ if !aboard && run.is_bag_full() => {
            to("The bag is full. Back to the lit door.", Action::Board)
        }
        _ if !aboard && run.trips >= 2 => Goal::default(),
        _ if !aboard && run.bag.is_empty() => only("Search for coal and scrap."),
        _ if !aboard => to("Carry it back to the lit door.", Action::Board),
        Journey::Docked(_) if is_new => to(
            "Out by the side door. Coal feeds the train, scrap mends it.",
            Action::StepOut,
        ),
        Journey::Docked(_) => to("Out by the side door.", Action::StepOut),
        Journey::Leg { .. } if is_new => only("Look around. You arrive in a minute."),
        _ if run.cars_open == 1 && run.scrap >= HEATING_SCRAP => to(
            &format!("Mend the heating at the frozen door, {HEATING_SCRAP} scrap."),
            Action::CarDoor(1),
        ),
        Journey::Leg { .. } => Goal::default(),
        Journey::Rolling if is_new => to(
            "Choose a stop at the route table, by the stove.",
            Action::RouteTable,
        ),
        Journey::Rolling if run.cars_open == 1 => to(
            &format!(
                "Find scrap. The frozen door takes {HEATING_SCRAP}, you have {}.",
                run.scrap
            ),
            Action::RouteTable,
        ),
        Journey::Rolling if run.cars_open == 2 && !run.has_key => only("Find the key to car 3."),
        Journey::Rolling if run.cars_open == 2 => only("Open car 3. You have the key."),
        Journey::Rolling if !run.plough => only(&format!("Mend the plough, {PLOUGH_SCRAP} scrap.")),
        Journey::Rolling => only(&format!("Cross the Gap, {CROSSING_COAL} coal.")),
    }
}
