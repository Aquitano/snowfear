//! The page of the drawings that a facility gives away, and what all pages are made of.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, TEXT, apart, backdrop, choice, column, enamel::Plate, ink, lettering,
    padded, put, row, spawn_sheet,
};
use crate::{
    menu::{Menu, MenuKind, ROWS},
    run::{Run, Screen},
};

/// Only the marked row says more, in two lines under all of them. The rows stay where they are for the
/// mouse.
const WIDTH: f32 = 352.0;
const HINT_HEIGHT: f32 = 28.0;

pub const NO_PIP: Color = Color::srgba(1.0, 1.0, 1.0, 0.1);

pub fn pip_node() -> Node {
    Node {
        width: px(5),
        height: px(8),
        margin: UiRect::left(px(2)),
        ..default()
    }
}

/// A row or card that the mouse can point at.
#[derive(Component, Clone, Copy)]
pub struct Pick(pub usize);

/// A click beside this closes the page.
#[derive(Component)]
pub struct Sheet;

#[derive(Component)]
pub struct Backdrop;

#[derive(Component, Clone, Copy)]
pub enum Line {
    Title,
    Note,
    Label(usize),
    Hint,
}

/// Pages are only there while one is open. Nodes cost time even when nobody sees them.
pub fn turn_page(
    mut commands: Commands,
    font: Res<Font>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    backdrop: Option<Single<Entity, With<Backdrop>>>,
) {
    // The others have pages of their own.
    let is_open = menu.kind == Some(MenuKind::Blueprints) && *screen.get() != Screen::Over;
    match backdrop {
        Some(backdrop) if !is_open => commands.entity(*backdrop).despawn(),
        None if is_open => spawn_pages(&mut commands, &font),
        _ => {}
    }
}

fn spawn_pages(commands: &mut Commands, font: &Font) {
    let sheet = Node {
        max_width: percent(98),
        padding: UiRect::all(px(11)),
        ..column(4.0)
    };
    spawn_sheet(commands, (Backdrop, backdrop()), sheet, |page| {
        page.spawn(row(8.0)).with_children(|head| {
            head.spawn((Plate::Sign.node(), padded(6.0, 1.0)))
                .with_child((Line::Title, ink(font, "", INK)));
            head.spawn((Line::Note, lettering(font, "", 1.0, DIM)));
        });
        page.spawn(column(1.0)).with_children(|table| {
            for index in 0..ROWS {
                let row = Node {
                    width: px(WIDTH),
                    padding: UiRect::axes(px(3), px(1)),
                    ..row(5.0)
                };
                table
                    .spawn((Pick(index), Plate::Row { lit: false }.node(), row))
                    .with_child((Line::Label(index), lettering(font, "", 1.0, TEXT)));
            }
        });
        page.spawn((
            Line::Hint,
            lettering(font, "", 1.0, DIM),
            Node {
                width: px(WIDTH),
                min_height: px(HINT_HEIGHT),
                padding: UiRect::horizontal(px(3)),
                ..default()
            },
        ));
        page.spawn(apart(8.0)).with_children(|hints| {
            choice(hints, font, "ESC", "back", DIM);
        });
    });
}

pub fn fill_pages(
    run: Res<Run>,
    menu: Res<Menu>,
    mut picks: Query<(&Pick, &mut Node, &mut Plate)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    // The rows of the other pages belong to them.
    let Some(kind) = menu.kind.filter(|kind| *kind == MenuKind::Blueprints) else {
        return;
    };
    let rows = menu.rows(&run);
    for (pick, mut node, mut plate) in &mut picks {
        super::show(&mut node, pick.0 < rows.len());
        let lit = menu.cursor == pick.0;
        plate.set_if_neq(Plate::Row { lit });
    }
    for (line, mut text, mut color) in &mut lines {
        let words = match *line {
            Line::Title => kind.title().into(),
            Line::Note => kind.note(&run),
            Line::Hint => rows
                .get(menu.cursor)
                .map_or(String::new(), |row| row.detail.clone()),
            Line::Label(index) => {
                let Some(row) = rows.get(index) else { continue };
                let is_marked = menu.cursor == index;
                color.set_if_neq(TextColor(if is_marked { ACCENT } else { TEXT }));
                row.label.clone()
            }
        };
        put(&mut text, words);
    }
}
