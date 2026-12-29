//! A small plate between the instruments. In the solo tour it names the boss that waits for the player.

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

pub fn spawn(hud: &mut ChildSpawnerCommands, font: &Font) {
    hud.spawn((
        Plate,
        BackgroundColor(SHADE),
        Node {
            display: Display::None,
            width: px(154),
            padding: UiRect::axes(px(4), px(1)),
            justify_content: JustifyContent::SpaceBetween,
            ..row(2.)
        },
    ))
    .with_children(|line| {
        line.spawn((Name, lettering(font, "", 1., TEXT)));
        line.spawn(lettering(font, "Move to fight", 1., ACCENT));
    });
}

pub fn update(
    run: Res<Run>,
    enemies: Query<&Stranger>,
    mut plate: Single<&mut Node, With<Plate>>,
    mut name: Single<&mut Text, With<Name>>,
) {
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
    }
}
