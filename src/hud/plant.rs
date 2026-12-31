//! A small plate between the instruments. In the solo tour it names the boss that waits for the player, or the
//! map one flies over.

use bevy::prelude::*;

use super::{ACCENT, Font, SHADE, TEXT, lettering, put, row, show};
use crate::{
    run::{Journey, Run},
    stops::boss_kind,
    strangers::Stranger,
};

#[derive(Component)]
pub struct Plate;
#[derive(Component)]
pub struct Name;
#[derive(Component)]
pub struct Way;

pub fn spawn(hud: &mut ChildSpawnerCommands, font: &Font) {
    hud.spawn((
        Plate,
        BackgroundColor(SHADE),
        Node {
            display: Display::None,
            min_width: px(154),
            column_gap: px(10),
            padding: UiRect::axes(px(4), px(1)),
            justify_content: JustifyContent::SpaceBetween,
            ..row(2.)
        },
    ))
    .with_children(|line| {
        line.spawn((Name, lettering(font, "", 1., TEXT)));
        line.spawn((Way, lettering(font, "", 1., ACCENT)));
    });
}

pub fn update(
    run: Res<Run>,
    enemies: Query<&Stranger>,
    mut plate: Single<&mut Node, With<Plate>>,
    mut name: Single<&mut Text, (With<Name>, Without<Way>)>,
    mut way: Single<&mut Text, With<Way>>,
) {
    if let Some((number, stop)) = crate::tryout::flight(&run) {
        show(&mut plate, true);
        put(&mut name, format!("Map {number}. {}", stop.name()));
        put(&mut way, {
            let [back, next, wide] =
                [KeyCode::KeyQ, KeyCode::KeyE, KeyCode::KeyR].map(crate::settings::key);
            format!("{back} back   {next} next   {wide} wide   P land")
        });
        return;
    }
    let boss = match run.journey {
        Journey::Docked(stop) if crate::tryout::watching_boss(&run) => boss_kind(stop),
        _ => None,
    };
    let is_awake = |it: &Stranger| {
        it.is_boss() && it.health() > 0. && (it.is_hunting() || it.health_share() < 1.)
    };
    let boss = boss.filter(|_| enemies.iter().any(is_awake));
    show(&mut plate, boss.is_some());
    if let Some(boss) = boss {
        put(&mut name, boss.title().into());
        put(&mut way, "Move to fight".into());
    }
}
