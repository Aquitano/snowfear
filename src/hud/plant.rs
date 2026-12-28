//! A small plate between the instruments: what the Custodian does once the fight begins. How much is left of him stands in `hud::boss`.

use bevy::prelude::*;

use super::{ACCENT, DIM, Font, PLAN, SHADE, TEXT, column, lettering, row};
use crate::{
    bosses::Bout,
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
    let branch = stop.and_then(boss_kind);
    let is_known =
        stop == Some(Stop::Station) || branch.is_some() && crate::tryout::watching_boss(&run);
    let Some((boss, bout)) = boss.filter(|_| is_known) else {
        if plate.display != Display::None {
            plate.display = Display::None;
        }
        return;
    };
    let (label, detail, paint) = match boss.is_facility_guardian() {
        true => {
            // Its name stands over the bar with what is left of it, and what it does one sees.
            let open = crate::bosses::is_open(bout);
            ("", if open { "OPEN" } else { "" }, PLAN)
        }
        false => (
            branch.map_or("", |kind| kind.title()),
            "Move to fight",
            ACCENT,
        ),
    };
    let wanted = match detail.is_empty() {
        true => Display::None,
        false => Display::Flex,
    };
    if plate.display != wanted {
        plate.display = wanted;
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
