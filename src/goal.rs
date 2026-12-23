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
        _ if !aboard && person.is_bag_full() => {
            to("The bag is full. Back to the lit door.", Action::Board)
        }
        _ if !aboard && run.trips >= 2 => Goal::default(),
        _ if !aboard && person.bag.is_empty() && is_new && run.is_together() => {
            only("Search for coal and scrap. The sledge takes both of you.")
        }
        _ if !aboard && person.bag.is_empty() => only("Search for coal and scrap."),
        _ if !aboard => to("Carry it back to the lit door.", Action::Board),
        Journey::Docked(_) if is_new => to(
            "Out by the side door. Coal feeds the train, scrap mends it.",
            Action::StepOut,
        ),
        Journey::Docked(_) => to("Out by the side door.", Action::StepOut),
        Journey::Leg { .. } if is_new => only("Look around. You arrive in a minute."),
        _ if run.cars_open == 1 && run.scrap >= run.heating_scrap() => to(
            &format!(
                "Mend the heating at the frozen door, {} scrap.",
                run.heating_scrap()
            ),
            Action::CarDoor(1),
        ),
        Journey::Leg { .. } => Goal::default(),
        Journey::Rolling if is_new => to(
            "Choose a stop at the route table, by the stove.",
            Action::RouteTable,
        ),
        Journey::Rolling if run.cars_open == 1 => to(
            &format!(
                "Find scrap. The frozen door takes {}, you have {}.",
                run.heating_scrap(),
                run.scrap
            ),
            Action::RouteTable,
        ),
        Journey::Rolling if run.cars_open == 2 && !run.has_key => only("Find the key to car 3."),
        Journey::Rolling if run.cars_open == 2 => only("Open car 3. You have the key."),
        Journey::Rolling if !run.plough => {
            only(&format!("Mend the plough, {} scrap.", run.plough_scrap()))
        }
        Journey::Rolling => only(&format!(
            "Cross the Gap, {} coal.",
            run.coal_cost(Destination::Gap)
        )),
    }
}
