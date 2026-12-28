//! A small plate between the instruments: where to go in the plant, and what the Custodian does once the
//! fight begins. How much is left of him stands in `hud::boss`.

use bevy::prelude::*;

use super::{ACCENT, DIM, Font, PLAN, SHADE, TEXT, column, lettering, row};
use crate::{
    bosses::Bout,
    hints::Hint,
    run::{Journey, Run},
    stops::{Stop, boss_kind},
    strangers::Stranger,
};

#[derive(Component)]
pub struct Plate;
#[derive(Component)]
pub struct Line;
#[derive(Component)]
pub struct Name;
#[derive(Component)]
pub struct State;

pub fn spawn(hud: &mut ChildSpawnerCommands, font: &Font) {
    hud.spawn((
        Plate,
        BackgroundColor(SHADE),
        Node {
            display: Display::None,
            width: px(154),
            padding: UiRect::axes(px(4), px(1)),
            ..column(1.)
        },
    ))
    .with_children(|panel| {
        panel
            .spawn((
                Line,
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(2.)
                },
            ))
            .with_children(|line| {
                line.spawn((Name, lettering(font, "", 1., TEXT)));
                line.spawn((State, lettering(font, "", 1., DIM)));
            });
    });
}

pub fn update(
    run: Res<Run>,
    enemies: Query<(&Stranger, &Bout)>,
    mut plate: Single<&mut Node, With<Plate>>,
    mut line: Single<&mut Node, (With<Line>, Without<Plate>)>,
    mut name: Single<&mut Text, With<Name>>,
    mut state: Single<(&mut Text, &mut TextColor), (With<State>, Without<Name>)>,
) {
    let stop = match run.journey {
        Journey::Docked(stop) => Some(stop),
        _ => None,
    };
    let boss = enemies.iter().find(|(it, _)| {
        (it.is_facility_guardian() || it.is_boss())
            && (it.is_hunting() || it.health_share() < 1.)
            && it.health() > 0.
    });
    // Until somebody is stuck, only the plant itself says where to go.
    let is_told = run.hint() >= Hint::Line || !run.is_at_the_core() || run.station.cooling() > 0;
    let plant = stop == Some(Stop::Station) && is_told;
    let branch = stop.and_then(boss_kind);
    let waits = crate::tryout::watching_boss(&run);
    let show = plant || (branch.is_some() && boss.is_some() && waits);
    if !show {
        if plate.display != Display::None {
            plate.display = Display::None;
        }
        return;
    }
    let (label, detail, paint) = match boss {
        Some((guardian, bout)) if guardian.is_facility_guardian() => {
            let (status, venting) = crate::bosses::status(bout);
            let tint = if venting { PLAN } else { ACCENT };
            // The name stands over the bar with what is left of him.
            ("", status, tint)
        }
        Some(_) => (
            branch.map_or("", |kind| kind.title()),
            "Move to fight",
            ACCENT,
        ),
        _ => run.station.sign(),
    };
    if plate.display != Display::Flex {
        plate.display = Display::Flex;
    }
    let wanted = match label.is_empty() {
        true => JustifyContent::Center,
        false => JustifyContent::SpaceBetween,
    };
    if line.justify_content != wanted {
        line.justify_content = wanted;
    }
    name.set_if_neq(Text::new(label));
    state.0.set_if_neq(Text::new(detail));
    state.1.set_if_neq(TextColor(paint));
}
