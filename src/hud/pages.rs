//! The pages: routes, workbench, things to build, and pause.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, REFUSED, TEXT, cap, choice,
    enamel::Plate,
    ink, key_of, legend, lettering,
    line::{self, LineMap},
    pack::tab,
    placed, put,
};
use crate::{
    art::Art,
    menu::{Menu, MenuKind, MenuRow, ROWS},
    run::{Run, Screen},
    sound::{By, Cue},
    train::Kind,
};

const CELL_WIDTHS: [f32; 3] = [32.0, 32.0, 40.0];
const WIDTH: f32 = 290.0;
const REFUSAL_SHOWS: f32 = 0.35;
const CONTROLS: [&[(&str, &str)]; 4] = [
    &[("WASD", "walk"), ("SPACE", "dash"), ("E", "use things")],
    &[
        ("LEFT", "use what you hold"),
        ("RIGHT", "strike with the bar"),
    ],
    &[("1", ""), ("2", ""), ("3", "quick slots"), ("R", "load")],
    &[("B", "build"), ("TAB", "pack and recipes"), ("M", "")],
];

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
    Table,
    Controls,
    /// How to leave the page.
    Back,
    Headings,
    /// Gone from pages that do not need it.
    Column(usize),
    /// The line with the ways on.
    Map,
    /// The other page that lies behind this one.
    PackTab,
    Picture(usize),
    /// Keeps the names in line, whatever the pictures are like.
    PictureFrame,
    /// Under the name of a stop.
    Hint,
    Detail,
}

#[derive(Component, Clone, Copy)]
pub enum Line {
    Title,
    Note,
    Heading(usize),
    Label(usize),
    Cell(usize, usize),
    Hint(usize),
    Detail,
    /// What the key does with a row.
    Choice,
    /// How many rows do not fit on the page.
    More,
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
    // The pack and the cards of a level have pages of their own.
    let is_table = !matches!(menu.kind, None | Some(MenuKind::Pack | MenuKind::Learn));
    let is_open = is_table && *screen.get() != Screen::Over;
    match backdrop {
        Some(backdrop) if !is_open => commands.entity(*backdrop).despawn(),
        None if is_open => spawn_pages(&mut commands, &font, images.add(line::blank())),
        _ => {}
    }
}

fn spawn_pages(commands: &mut Commands, font: &Font, map: Handle<Image>) {
    commands
        .spawn((
            Backdrop,
            placed(Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            }),
            GlobalZIndex(1),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Sheet,
                    Plate::Page.node(),
                    Node {
                        max_width: percent(98),
                        padding: UiRect::all(px(11)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        ..default()
                    },
                ))
                .with_children(|page| {
                    page.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|head| {
                        head.spawn((Part::PackTab, Node::default()))
                            .with_children(|other| tab(other, font, "PACK", false));
                        head.spawn((
                            Plate::Sign.node(),
                            Node {
                                padding: UiRect::axes(px(6), px(1)),
                                ..default()
                            },
                        ))
                        .with_child((Line::Title, ink(font, "", INK)));
                        head.spawn((Line::Note, lettering(font, "", 1.0, DIM)));
                    });
                    page.spawn((
                        Part::Map,
                        LineMap,
                        ImageNode::new(map),
                        Node {
                            margin: UiRect::vertical(px(3)),
                            ..default()
                        },
                    ));
                    spawn_table(page, font);
                    page.spawn((
                        Part::Controls,
                        Node {
                            margin: UiRect::top(px(4)),
                            ..default()
                        },
                    ))
                    .with_children(|parent| spawn_controls(parent, font));
                    page.spawn(Node {
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|hints| {
                        hints
                            .spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: px(3),
                                ..default()
                            })
                            .with_children(|pick| {
                                cap(pick, font, "E");
                                pick.spawn((Line::Choice, lettering(font, "", 1.0, DIM)));
                            });
                        hints
                            .spawn((Part::Back, Node::default()))
                            .with_children(|back| choice(back, font, "ESC", "back", DIM));
                        hints.spawn((Line::More, lettering(font, "", 1.0, ACCENT)));
                    });
                });
        });
}

/// What each key does.
pub fn spawn_controls(parent: &mut ChildSpawnerCommands, font: &Font) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            ..default()
        })
        .with_children(|lines| {
            for keys in CONTROLS {
                lines
                    .spawn(Node {
                        column_gap: px(7),
                        ..default()
                    })
                    .with_children(|line| {
                        for (key, label) in keys.iter().copied() {
                            let presses = key_of(key).filter(|key| *key == KeyCode::KeyM);
                            legend(line, font, key, label, DIM, presses);
                        }
                    });
            }
        });
}

fn spawn_table(page: &mut ChildSpawnerCommands, font: &Font) {
    let columns = || Node {
        width: px(WIDTH),
        padding: UiRect::axes(px(3), px(1)),
        align_items: AlignItems::Center,
        column_gap: px(5),
        ..default()
    };
    let cell = |column: usize| Node {
        width: px(CELL_WIDTHS[column]),
        justify_content: JustifyContent::FlexEnd,
        ..default()
    };
    let space = || Node {
        flex_grow: 1.0,
        ..default()
    };
    page.spawn((
        Part::Table,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        },
    ))
    .with_children(|table| {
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
                    row.spawn((
                        Part::PictureFrame,
                        Node {
                            width: px(24),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .with_child((
                        Part::Picture(index),
                        ImageNode::default(),
                        Node {
                            max_width: px(24),
                            max_height: px(14),
                            ..default()
                        },
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn((Line::Label(index), lettering(font, "", 1.0, TEXT)));
                        words.spawn((
                            Part::Hint,
                            Line::Hint(index),
                            lettering(font, "", 1.0, DIM),
                            Node {
                                max_width: px(170),
                                ..default()
                            },
                        ));
                    });
                    row.spawn(space());
                    for column in 0..CELL_WIDTHS.len() {
                        row.spawn((Part::Column(column), cell(column))).with_child((
                            Line::Cell(index, column),
                            lettering(font, "", 1.0, TEXT),
                        ));
                    }
                });
        }
        table.spawn((
            Part::Detail,
            Line::Detail,
            lettering(font, "", 1.0, DIM),
            Node {
                width: px(WIDTH),
                margin: UiRect::top(px(3)),
                padding: UiRect::horizontal(px(3)),
                min_height: px(24),
                ..default()
            },
        ));
    });
}

pub fn fill_pages(
    time: Res<Time<Real>>,
    run: Res<Run>,
    menu: Res<Menu>,
    art: Res<Art>,
    mut cues: MessageReader<By>,
    mut refused: Local<f32>,
    mut parts: Query<(&Part, &mut Node, Option<&mut ImageNode>), Without<Pick>>,
    mut picks: Query<(&Pick, &mut Node, &mut Plate)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    *refused = (*refused - time.delta_secs()).max(0.0);
    if cues.read().any(|cue| cue.0 == Cue::MenuRefuse) {
        *refused = REFUSAL_SHOWS;
    }
    let rows = menu.rows(&run);
    let headings = menu.kind.map_or([""; 3], MenuKind::headings);
    let first = menu.first_row();
    let is_a_route = menu.kind == Some(MenuKind::Routes);
    for (part, mut node, picture) in &mut parts {
        let visible = match part {
            Part::Table => true,
            Part::Back => true,
            Part::Controls => menu.kind == Some(MenuKind::Pause),
            Part::Headings => !headings[1].is_empty(),
            Part::Column(column) => !headings[*column].is_empty(),
            Part::Map => is_a_route,
            Part::PackTab => menu.kind == Some(MenuKind::Recipes),
            Part::PictureFrame => rows.iter().any(|row| row.look.is_some()),
            Part::Hint => is_a_route,
            Part::Detail => !is_a_route,
            Part::Picture(index) => {
                let look = rows.get(first + index).and_then(|row| row.look);
                if let (Some(look), Some(mut picture)) = (look, picture) {
                    let image = art.image(look);
                    if picture.image != image {
                        picture.image = image;
                    }
                }
                look.is_some()
            }
        };
        super::show(&mut node, visible);
    }
    let Some(kind) = menu.kind else {
        return;
    };
    for (pick, mut node, mut plate) in &mut picks {
        super::show(&mut node, first + pick.0 < rows.len());
        let lit = menu.cursor == first + pick.0;
        plate.set_if_neq(Plate::Row { lit });
    }
    let tint = |index: usize, row: &MenuRow| match (row.enabled, menu.cursor == index) {
        (false, true) if *refused > 0.0 => REFUSED,
        (false, true) => Color::srgb(0.66, 0.60, 0.50),
        (false, false) => Color::srgb(0.45, 0.47, 0.52),
        (true, true) => ACCENT,
        (true, false) => TEXT,
    };
    for (line, mut text, mut color) in &mut lines {
        let words = match *line {
            Line::Title => kind.title().into(),
            Line::Note => {
                let is_urgent = kind.is_urgent(&run);
                color.set_if_neq(TextColor(if is_urgent { REFUSED } else { DIM }));
                kind.note(&run)
            }
            Line::Heading(column) => headings[column].into(),
            Line::Detail => rows
                .get(menu.cursor)
                .map_or(String::new(), |row| row.detail.clone()),
            Line::Hint(index) => rows
                .get(first + index)
                .map_or(String::new(), |row| row.detail.clone()),
            Line::Choice => match kind {
                MenuKind::Recipes => rows.get(menu.cursor).map_or("", |row| row.verb),
                MenuKind::Routes => "go there",
                MenuKind::Bench(Kind::Stand) => "lay it in the gun vice",
                MenuKind::Bench(_) => "lay it on the workbench",
                _ => "choose",
            }
            .into(),
            Line::More => match menu.hidden(rows.len()) {
                (0, 0) => String::new(),
                (0, below) => format!("{below} more below"),
                (above, 0) => format!("{above} more above"),
                (above, below) => format!("{above} above, {below} below"),
            },
            Line::Label(index) => {
                let index = first + index;
                let Some(row) = rows.get(index) else { continue };
                color.set_if_neq(TextColor(tint(index, row)));
                row.label.clone()
            }
            Line::Cell(index, column) => {
                let index = first + index;
                let Some(row) = rows.get(index) else { continue };
                color.set_if_neq(TextColor(tint(index, row)));
                row.cells[column].clone()
            }
        };
        put(&mut text, words);
    }
}

/// Draws the ways on, on the page of routes.
pub use line::draw_line as draw_route;
