//! A small plate between the instruments. The boss name replaces the route hint
//! once the fight begins. The bar is split at the same thresholds as the fight.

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
pub struct Name;
#[derive(Component)]
pub struct State;
#[derive(Component)]
pub struct Gauge;
#[derive(Component)]
pub struct Health;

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
            .spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(2.)
            })
            .with_children(|line| {
                line.spawn((Name, lettering(font, "", 1., TEXT)));
                line.spawn((State, lettering(font, "", 1., DIM)));
            });
        panel
            .spawn((
                Gauge,
                BackgroundColor(Color::srgb(0.13, 0.12, 0.13)),
                Node {
                    height: px(4),
                    width: percent(100),
                    ..default()
                },
            ))
            .with_children(|gauge| {
                gauge.spawn((
                    Health,
                    BackgroundColor(ACCENT),
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                ));
                for i in 1..=3 {
                    gauge.spawn((
                        BackgroundColor(Color::srgb(0.06, 0.06, 0.08)),
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(25 * i),
                            height: percent(100),
                            width: px(1),
                            ..default()
                        },
                    ));
                }
            });
    });
}

pub fn update(
    run: Res<Run>,
    enemies: Query<(&Stranger, &Bout)>,
    mut plate: Single<&mut Node, With<Plate>>,
    mut gauge: Single<&mut Node, (With<Gauge>, Without<Plate>)>,
    mut fill: Single<
        (&mut Node, &mut BackgroundColor),
        (With<Health>, Without<Gauge>, Without<Plate>),
    >,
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
    let plant = stop == Some(Stop::Station);
    let branch = stop.and_then(boss_kind);
    let show = plant || (branch.is_some() && boss.is_some());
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
            ("The Custodian", status, tint)
        }
        Some((_, _)) => {
            let cue = if crate::tryout::watching_boss(&run) {
                "Move to fight"
            } else {
                ""
            };
            (branch.map_or("", |kind| kind.title()), cue, ACCENT)
        }
        _ => run.station.sign(),
    };
    if plate.display != Display::Flex {
        plate.display = Display::Flex;
    }
    name.set_if_neq(Text::new(label));
    state.0.set_if_neq(Text::new(detail));
    state.1.set_if_neq(TextColor(paint));
    let active = if boss.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if gauge.display != active {
        gauge.display = active;
    }
    if let Some((boss, _)) = boss {
        let amount = percent(100. * boss.health_share());
        if fill.0.width != amount {
            fill.0.width = amount;
        }
        fill.1.set_if_neq(BackgroundColor(paint));
    }
}
