//! The pages: routes, workbench, kit and pause.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, REFUSED, TEXT, cap, choice, enamel::Plate, ink, key_of, legend,
    lettering, placed, put,
};
use crate::{
    art::Art,
    gear::{Gear, Kit},
    menu::{MenuKind, MenuRow},
    own::Own,
    run::{Run, Screen},
    sound::{By, Cue},
};

const ROWS: usize = 6;
const CELL_WIDTHS: [f32; 3] = [32.0, 32.0, 72.0];
const REFUSAL_SHOWS: f32 = 0.35;
const CONTROLS: [[(&str, &str); 5]; 2] = [
    [
        ("WASD", "walk"),
        ("E", "use"),
        ("SPACE", "hit"),
        ("Q", "drop"),
        ("ESC", "pause"),
    ],
    [
        ("F", "flare"),
        ("R", "fire can"),
        ("G", "bell line"),
        ("M", "sound on"),
        ("", ""),
    ],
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
    Kits,
    Controls,
    /// How to leave the page.
    Back,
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
    Cell(usize, usize),
    Detail,
}

/// Pages are only there while one is open. Nodes cost time even when nobody sees them.
pub fn turn_page(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    own: Res<Own>,
    screen: Res<State<Screen>>,
    backdrop: Option<Single<Entity, With<Backdrop>>>,
) {
    let is_open = own.menu.is_open() && *screen.get() != Screen::Over;
    match backdrop {
        Some(backdrop) if !is_open => commands.entity(*backdrop).despawn(),
        None if is_open => spawn_pages(&mut commands, &font, &art),
        _ => {}
    }
}

fn spawn_pages(commands: &mut Commands, font: &Font, art: &Art) {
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
                    spawn_table(page, font);
                    spawn_kits(page, font, art);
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
                        choice(hints, font, "E", "choose", DIM);
                        hints
                            .spawn((Part::Back, Node::default()))
                            .with_children(|back| choice(back, font, "ESC", "back", DIM));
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
                        for (key, label) in keys.into_iter().filter(|(key, _)| !key.is_empty()) {
                            let presses = key_of(key).filter(|key| *key == KeyCode::KeyM);
                            legend(line, font, key, label, DIM, presses);
                        }
                    });
            }
            let mouse = "Mouse: point at things. Left walks and uses, right hits.";
            lines.spawn(lettering(font, mouse, 1.0, DIM));
        });
}

fn spawn_table(page: &mut ChildSpawnerCommands, font: &Font) {
    let columns = || Node {
        width: px(270),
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
                    cap(row, font, ["1", "2", "3", "4", "5", "6"][index]);
                    row.spawn((Line::Label(index), lettering(font, "", 1.0, TEXT)));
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
            Line::Detail,
            lettering(font, "", 1.0, DIM),
            Node {
                width: px(270),
                margin: UiRect::top(px(3)),
                padding: UiRect::horizontal(px(3)),
                min_height: px(24),
                ..default()
            },
        ));
    });
}

fn spawn_kits(page: &mut ChildSpawnerCommands, font: &Font, art: &Art) {
    page.spawn((
        Part::Kits,
        Node {
            column_gap: px(4),
            ..default()
        },
    ))
    .with_children(|cards| {
        for (index, kit) in Kit::ALL.into_iter().enumerate() {
            cards
                .spawn((
                    Pick(index),
                    Plate::Card { lit: false }.node(),
                    Node {
                        width: px(116),
                        min_width: px(0),
                        padding: UiRect::all(px(5)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        ..default()
                    },
                ))
                .with_children(|card| {
                    card.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(4),
                        ..default()
                    })
                    .with_children(|head| {
                        cap(head, font, ["1", "2", "3"][index]);
                        head.spawn((Line::Label(index), lettering(font, kit.name(), 1.0, TEXT)));
                    });
                    card.spawn((
                        Plate::Socket.node(),
                        Node {
                            height: px(24),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: px(3),
                            ..default()
                        },
                    ))
                    .with_children(|shelf| {
                        for (gear, count) in Gear::ALL.into_iter().zip(kit.contents()) {
                            for _ in 0..count {
                                shelf.spawn((
                                    ImageNode::new(art.image(gear.look())),
                                    Node {
                                        max_height: px(20),
                                        max_width: px(20),
                                        ..default()
                                    },
                                ));
                            }
                        }
                    });
                    card.spawn(lettering(font, kit.about(), 1.0, DIM));
                });
        }
    });
}

pub fn fill_pages(
    time: Res<Time<Real>>,
    run: Res<Run>,
    own: Res<Own>,
    mut cues: MessageReader<By>,
    mut refused: Local<f32>,
    mut parts: Query<(&Part, &mut Node), Without<Pick>>,
    mut picks: Query<(&Pick, &mut Node, &mut Plate)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    *refused = (*refused - time.delta_secs()).max(0.0);
    if cues
        .read()
        .any(|cue| *cue == By(own.player.who, Cue::MenuRefuse))
    {
        *refused = REFUSAL_SHOWS;
    }
    let menu = &own.menu;
    let rows = menu.rows(&run, own.player.who);
    let headings = menu.kind.map_or([""; 3], MenuKind::headings);
    let is_kit = menu.kind == Some(MenuKind::Kit);
    for (part, mut node) in &mut parts {
        let visible = match part {
            Part::Table => !is_kit,
            Part::Kits => is_kit,
            Part::Controls => menu.kind == Some(MenuKind::Pause),
            Part::Back => !is_kit,
            Part::Headings => !headings[0].is_empty(),
            Part::Column(column) => !headings[*column].is_empty(),
        };
        super::show(&mut node, visible);
    }
    let Some(kind) = menu.kind else {
        return;
    };
    for (pick, mut node, mut plate) in &mut picks {
        super::show(&mut node, pick.0 < rows.len());
        let lit = menu.cursor == pick.0;
        plate.set_if_neq(match *plate {
            Plate::Card { .. } => Plate::Card { lit },
            _ => Plate::Row { lit },
        });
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
            Line::Note => menu.note(&run),
            Line::Heading(column) => headings[column].into(),
            Line::Detail => rows
                .get(menu.cursor)
                .map_or(String::new(), |row| row.detail.into()),
            Line::Label(index) => {
                let Some(row) = rows.get(index) else { continue };
                color.set_if_neq(TextColor(tint(index, row)));
                row.label.clone()
            }
            Line::Cell(index, column) => {
                let Some(row) = rows.get(index) else { continue };
                color.set_if_neq(TextColor(tint(index, row)));
                row.cells[column].clone()
            }
        };
        put(&mut text, words);
    }
}
