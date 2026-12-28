//! What somebody reads who lies there and can only wait.

use bevy::prelude::*;

use super::{
    Fine, Font, REFUSED, SHADE, TEXT, column, enamel::Plate, lettering, moment::Moment, padded,
    placed, put, show,
};
use crate::{
    menu::Menu,
    own::Own,
    run::{Run, Screen},
};

#[derive(Component)]
pub enum Down {
    Page,
    Title,
    Line,
    Groove,
    Bar,
}

/// Pixels of the bar that fills while somebody pulls.
const LONG: f32 = 90.0;

pub fn spawn_down(commands: &mut Commands, font: &Font) {
    let page = Node {
        display: Display::None,
        // Under the line, and over the heads of whoever comes to help.
        top: percent(11),
        left: px(0),
        right: px(0),
        align_items: AlignItems::Center,
        ..column(4.0)
    };
    commands
        .spawn((Down::Page, Fine, placed(page)))
        .with_children(|page| {
            page.spawn((Down::Title, lettering(font, "", 3.0, REFUSED)));
            page.spawn((
                Down::Line,
                BackgroundColor(SHADE),
                lettering(font, "", 1.0, TEXT),
                padded(4.0, 0.0),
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
    (menu, moment): (Res<Menu>, Res<Moment>),
    screen: Res<State<Screen>>,
    mut parts: Query<(&Down, &mut Node, Option<&mut Text>)>,
) {
    let lies = |who: usize| run.person(who).is_some_and(|it| it.fallen.is_some());
    let is_down = lies(own.player.who) && run.ending.is_none();
    let is_gone = run.is_gone(own.player.who);
    // Whoever lies there too is no help.
    let helper = own
        .others
        .iter()
        .filter(|(who, _)| !lies(*who))
        .map(|(who, at)| (at.tile.distance(own.tile), *who))
        .min_by(|(a, _), (b, _)| a.total_cmp(b));
    let is_shown =
        is_down && *screen.get() == Screen::Playing && !menu.is_open() && !moment.is_on();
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
            Down::Title => {
                let Some(mut text) = text else { continue };
                put(
                    &mut text,
                    match is_gone {
                        true => "YOU ARE DEAD",
                        false => "YOU ARE DOWN",
                    }
                    .into(),
                );
            }
            Down::Line => {
                let Some(mut text) = text else { continue };
                let line = match helper {
                    _ if is_gone => {
                        "Your bag is gone. You keep your guns. You are back once it is safe.".into()
                    }
                    _ if own.pulled > 0.0 => "Hold on".into(),
                    Some((away, who)) => format!(
                        "The {} can pull you up. {:.0} steps away",
                        run.name(who),
                        away.ceil()
                    ),
                    None => String::new(),
                };
                put(&mut text, line);
            }
        }
    }
}
