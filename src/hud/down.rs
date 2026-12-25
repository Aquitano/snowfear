//! What somebody reads who lies there and can only wait.

use bevy::prelude::*;

use super::{Font, REFUSED, SHADE, TEXT, enamel::Plate, lettering, placed, put, show};
use crate::{
    menu::Menu,
    own::Own,
    run::{Run, Screen},
};

#[derive(Component)]
pub enum Down {
    Page,
    Line,
    Groove,
    Bar,
}

/// Pixels of the bar that fills while somebody pulls.
const LONG: f32 = 90.0;

pub fn spawn_down(commands: &mut Commands, font: &Font) {
    let page = Node {
        display: Display::None,
        top: percent(20),
        left: px(0),
        right: px(0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        ..default()
    };
    commands
        .spawn((Down::Page, placed(page)))
        .with_children(|page| {
            page.spawn(lettering(font, "YOU ARE DOWN", 3.0, REFUSED));
            page.spawn((
                Down::Line,
                BackgroundColor(SHADE),
                lettering(font, "", 1.0, TEXT),
                Node {
                    padding: UiRect::horizontal(px(4)),
                    ..default()
                },
            ));
            page.spawn((
                Down::Groove,
                Plate::Socket.node(),
                Node {
                    width: px(LONG),
                    height: px(7),
                    padding: UiRect::all(px(1)),
                    ..default()
                },
            ))
            .with_children(|groove| {
                groove.spawn((
                    Down::Bar,
                    BackgroundColor(super::ACCENT),
                    Node {
                        width: percent(0),
                        height: percent(100),
                        ..default()
                    },
                ));
            });
        });
}

pub fn show_down(
    run: Res<Run>,
    own: Res<Own>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    mut parts: Query<(&Down, &mut Node, Option<&mut Text>)>,
) {
    let is_down = run.person(own.player.who).fallen.is_some() && run.ending.is_none();
    let is_shown = is_down && *screen.get() == Screen::Playing && !menu.is_open();
    for (part, mut node, text) in &mut parts {
        match part {
            Down::Page => show(&mut node, is_shown),
            Down::Groove => show(&mut node, own.pulled > 0.0),
            Down::Bar => {
                let width = percent(own.pulled.min(1.0) * 100.0);
                if node.width != width {
                    node.width = width;
                }
            }
            Down::Line => {
                let Some(mut text) = text else { continue };
                let line = match own.mate {
                    _ if own.pulled > 0.0 => "Hold on".into(),
                    Some(at) => {
                        let steps = at.tile.distance(own.tile).ceil();
                        format!("Your friend can pull you up. {steps:.0} steps away")
                    }
                    None => String::new(),
                };
                put(&mut text, line);
            }
        }
    }
}
