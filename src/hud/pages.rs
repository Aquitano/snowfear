//! The page of routes.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, LEFT, REFUSED, TEXT, apart, backdrop, cap, choice, column,
    enamel::Plate,
    ink, lettering,
    line::{self, LineMap},
    padded, put, row, spawn_sheet,
};
use crate::{
    menu::{Menu, MenuKind, ROWS},
    run::{Run, Screen},
};

const CELL_WIDTHS: [f32; 3] = [32.0, 32.0, 40.0];
/// Four ways on have to fit on a screen of 1080 lines, which is only 216 pixels high here. So only the
/// marked one says more, in two lines under all of them. The rows stay where they are for the mouse.
const WIDTH: f32 = 352.0;
const HINT_HEIGHT: f32 = 28.0;

/// How rich a stop can be in something.
const MOST_RICHES: u8 = 4;
pub const NO_PIP: Color = Color::srgba(1.0, 1.0, 1.0, 0.1);

/// One of the small blocks that show how much of something a stop has.
#[derive(Component)]
pub struct Pip {
    row: usize,
    column: usize,
    nth: u8,
}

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

#[derive(Component)]
pub enum Part {
    Headings,
    /// Gone from pages that do not need it.
    Column(usize),
}

#[derive(Component, Clone, Copy)]
pub enum Line {
    Title,
    Note,
    Heading(usize),
    Label(usize),
    Hint,
}

/// Pages are only there while one is open. Nodes cost time even when nobody sees them.
pub fn turn_page(
    mut commands: Commands,
    font: Res<Font>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    mut images: ResMut<Assets<Image>>,
    backdrop: Option<Single<Entity, With<Backdrop>>>,
) {
    // The others have pages of their own.
    let is_open = matches!(menu.kind, Some(MenuKind::Routes | MenuKind::Blueprints))
        && *screen.get() != Screen::Over;
    match backdrop {
        Some(backdrop) if !is_open => commands.entity(*backdrop).despawn(),
        None if is_open => {
            let map = (menu.kind == Some(MenuKind::Routes)).then(|| images.add(line::blank()));
            spawn_pages(&mut commands, &font, map);
        }
        _ => {}
    }
}

fn spawn_pages(commands: &mut Commands, font: &Font, map: Option<Handle<Image>>) {
    let has_map = map.is_some();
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
        if let Some(map) = map {
            page.spawn((
                LineMap,
                ImageNode::new(map),
                Node {
                    margin: UiRect::vertical(px(3)),
                    align_self: AlignSelf::Center,
                    ..default()
                },
            ));
        }
        spawn_table(page, font);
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
            if has_map {
                hints.spawn(row(3.0)).with_children(|pick| {
                    cap(pick, font, LEFT);
                    pick.spawn(lettering(font, "go there", 1.0, DIM));
                });
            }
            choice(hints, font, "ESC", "back", DIM);
        });
    });
}

fn spawn_table(page: &mut ChildSpawnerCommands, font: &Font) {
    let columns = || Node {
        width: px(WIDTH),
        padding: UiRect::axes(px(3), px(1)),
        ..row(5.0)
    };
    let cell = |column: usize| Node {
        width: px(CELL_WIDTHS[column]),
        flex_shrink: 0.0,
        justify_content: JustifyContent::FlexEnd,
        ..default()
    };
    let space = || Node {
        flex_grow: 1.0,
        ..default()
    };
    page.spawn(column(1.0)).with_children(|table| {
        table
            .spawn((Part::Headings, columns()))
            .with_children(|row| {
                row.spawn(space());
                for column in 0..CELL_WIDTHS.len() {
                    row.spawn((Part::Column(column), cell(column)))
                        .with_child((Line::Heading(column), lettering(font, "", 1.0, DIM)));
                }
            });
        for index in 0..ROWS {
            table
                .spawn((Pick(index), Plate::Row { lit: false }.node(), columns()))
                .with_children(|row| {
                    row.spawn((Line::Label(index), lettering(font, "", 1.0, TEXT)));
                    row.spawn(space());
                    for column in 0..CELL_WIDTHS.len() {
                        row.spawn((Part::Column(column), cell(column)))
                            .with_children(|cell| {
                                for nth in 0..MOST_RICHES {
                                    let pip = Pip {
                                        row: index,
                                        column,
                                        nth,
                                    };
                                    cell.spawn((pip, BackgroundColor(NO_PIP), pip_node()));
                                }
                            });
                    }
                });
        }
    });
}

pub fn fill_pages(
    run: Res<Run>,
    menu: Res<Menu>,
    mut parts: Query<(&Part, &mut Node), Without<Pick>>,
    mut pips: Query<(&Pip, &mut BackgroundColor)>,
    mut picks: Query<(&Pick, &mut Node, &mut Plate)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    // The rows of the other pages belong to them.
    let Some(kind) = menu
        .kind
        .filter(|kind| matches!(*kind, MenuKind::Routes | MenuKind::Blueprints))
    else {
        return;
    };
    let rows = menu.rows(&run);
    let headings = kind.headings();
    for (part, mut node) in &mut parts {
        let visible = match part {
            Part::Headings => !headings[1].is_empty(),
            Part::Column(column) => !headings[*column].is_empty(),
        };
        super::show(&mut node, visible);
    }
    for (pip, mut color) in &mut pips {
        let riches = (kind == MenuKind::Routes)
            .then(|| run.forks.get(pip.row).map(|fork| fork.stop.riches()))
            .flatten();
        let is_there = riches.is_some_and(|riches| pip.nth < riches[pip.column]);
        color.set_if_neq(BackgroundColor(match (is_there, menu.cursor == pip.row) {
            (true, true) => ACCENT,
            (true, false) => TEXT,
            (false, _) => NO_PIP,
        }));
    }
    for (pick, mut node, mut plate) in &mut picks {
        super::show(&mut node, pick.0 < rows.len());
        let lit = menu.cursor == pick.0;
        plate.set_if_neq(Plate::Row { lit });
    }
    let tint = |index: usize| if menu.cursor == index { ACCENT } else { TEXT };
    for (line, mut text, mut color) in &mut lines {
        let words = match *line {
            Line::Title => kind.title().into(),
            Line::Note => {
                let is_asking = menu.asked_at.is_some();
                let is_urgent = is_asking || kind.is_urgent(&run);
                color.set_if_neq(TextColor(if is_urgent { REFUSED } else { DIM }));
                match is_asking {
                    true => "There is no way back from here. Sure?".into(),
                    false => kind.note(&run),
                }
            }
            Line::Heading(column) => headings[column].into(),
            Line::Hint => rows
                .get(menu.cursor)
                .map_or(String::new(), |row| row.detail.clone()),
            Line::Label(index) => {
                let Some(row) = rows.get(index) else { continue };
                color.set_if_neq(TextColor(tint(index)));
                row.label.clone()
            }
        };
        put(&mut text, words);
    }
}

/// Draws the ways on, on the page of routes.
pub use line::draw_line as draw_route;
