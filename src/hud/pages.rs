//! The pages: routes, workbench, kit and pause.

use bevy::prelude::*;

use super::{
    ACCENT, COATS, DIM, Font, INK, REFUSED, Shown, Shows, TEXT, cap, choice_for, enamel::Plate,
    ink, legend, legend_for, lettering, placed, put,
};
use crate::{
    art::Art,
    controls::Button,
    gear::{Gear, Kit},
    menu::{Menu, MenuKind, MenuRow, menu_rows},
    run::{NAMES, Run},
    sound::Cue,
    view::Views,
};

const ROWS: usize = 6;
const CELL_WIDTHS: [f32; 3] = [32.0, 32.0, 72.0];
const REFUSAL_SHOWS: f32 = 0.35;
const CONTROLS: [&[(Shown, &str)]; 2] = [
    &[
        (Shown::Walk, "walk"),
        (Shown::Press(Button::Use), "use"),
        (Shown::Press(Button::Hit), "hit"),
        (Shown::Press(Button::Drop), "drop"),
        (Shown::Press(Button::Pause), "pause"),
    ],
    &[
        (Shown::Press(Button::Gear(Gear::Flare)), "flare"),
        (Shown::Press(Button::Gear(Gear::FireCan)), "fire can"),
        (Shown::Press(Button::Gear(Gear::BellLine)), "bell line"),
    ],
];

/// A row or card that the mouse can point at.
#[derive(Component, Clone, Copy)]
pub struct Pick(pub usize);

/// A click beside this closes the page.
#[derive(Component)]
pub struct Sheet;

#[derive(Component)]
pub enum Part {
    Backdrop,
    Table,
    Kits,
    /// What a player can press.
    Controls(usize),
    /// Whose keys they are, if there are two.
    Name,
    /// How to leave the page.
    Back,
    Headings,
    /// Gone from pages that do not need it.
    Column(usize),
    /// What the row under the cursor is good for.
    Detail,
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

pub fn spawn_pages(hud: &mut ChildSpawnerCommands, font: &Font, art: &Art) {
    hud.spawn((
        Part::Backdrop,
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
                    padding: UiRect::all(px(12)),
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
                for who in 0..2 {
                    page.spawn((
                        Part::Controls(who),
                        Node {
                            margin: UiRect::top(px(4)),
                            ..default()
                        },
                    ))
                    .with_children(|parent| spawn_controls(parent, font, who));
                }
                page.spawn(Node {
                    column_gap: px(8),
                    ..default()
                })
                .with_children(|hints| {
                    let choose = Shown::Press(Button::Use);
                    choice_for(hints, font, None, choose, "choose", DIM);
                    hints
                        .spawn((Part::Back, Node::default()))
                        .with_children(|back| {
                            choice_for(back, font, None, Shown::Back, "back", DIM)
                        });
                });
            });
    });
}

/// What each key of a player does.
pub fn spawn_controls(parent: &mut ChildSpawnerCommands, font: &Font, who: usize) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            ..default()
        })
        .with_children(|lines| {
            for (index, keys) in CONTROLS.into_iter().enumerate() {
                lines
                    .spawn(Node {
                        column_gap: px(7),
                        ..default()
                    })
                    .with_children(|line| {
                        if index == 0 {
                            line.spawn((
                                Part::Name,
                                Node {
                                    display: Display::None,
                                    ..default()
                                },
                            ))
                            .with_child(lettering(font, NAMES[who], 1.0, COATS[who]));
                        }
                        for (what, label) in keys {
                            let shows = Shows {
                                who: Some(who),
                                what: *what,
                                is_clickable: false,
                            };
                            legend_for(line, font, shows, label, DIM);
                        }
                        if index == 1 && who == 0 {
                            legend(line, font, "M", "sound on/off", DIM, Some(KeyCode::KeyM));
                        }
                    });
            }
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
            Part::Detail,
            Line::Detail,
            lettering(font, "", 1.0, DIM),
            Node {
                width: px(270),
                margin: UiRect::top(px(3)),
                padding: UiRect::horizontal(px(3)),
                min_height: px(28),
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
    menu: Res<Menu>,
    views: Res<Views>,
    mut cues: MessageReader<Cue>,
    mut refused: Local<f32>,
    mut parts: Query<(&Part, &mut Node), Without<Pick>>,
    mut picks: Query<(&Pick, &mut Node, &mut Plate)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    *refused = (*refused - time.delta_secs()).max(0.0);
    if cues.read().any(|cue| *cue == Cue::MenuRefuse) {
        *refused = REFUSAL_SHOWS;
    }
    let rows = menu
        .kind
        .map_or(Vec::new(), |kind| menu_rows(kind, &run, menu.who));
    let headings = menu.kind.map_or([""; 3], MenuKind::headings);
    let is_kit = menu.kind == Some(MenuKind::Kit);
    // With the keys of two players this page is so tall that the detail has to go to the top.
    let is_tall = menu.kind == Some(MenuKind::Pause) && run.is_together();
    let detail = || {
        let row = rows.get(menu.cursor);
        row.map_or(String::new(), |row| row.detail.into())
    };
    for (part, mut node) in &mut parts {
        if let Part::Backdrop = part {
            // One of two players goes on while the other reads, and has to see where.
            let is_furniture = matches!(menu.kind, Some(MenuKind::Routes | MenuKind::Bench));
            let place = match is_furniture && run.is_together() {
                false => JustifyContent::Center,
                true if views.is_on_the_left(menu.who) => JustifyContent::FlexStart,
                true => JustifyContent::FlexEnd,
            };
            if node.justify_content != place {
                node.justify_content = place;
            }
        }
        let visible = match *part {
            Part::Backdrop => menu.is_open(),
            Part::Table => !is_kit,
            Part::Kits => is_kit,
            Part::Controls(who) => menu.kind == Some(MenuKind::Pause) && who < run.crew.len(),
            Part::Name => run.is_together(),
            Part::Back => !is_kit,
            Part::Headings => !headings[0].is_empty(),
            Part::Column(column) => !headings[column].is_empty(),
            Part::Detail => !is_tall,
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
        (false, _) => Color::srgb(0.45, 0.47, 0.52),
        (true, true) => ACCENT,
        (true, false) => TEXT,
    };
    for (line, mut text, mut color) in &mut lines {
        let words = match *line {
            Line::Title => kind.title().into(),
            Line::Note if is_tall => detail(),
            Line::Note => kind.note(&run, menu.who),
            Line::Heading(column) => headings[column].into(),
            Line::Detail => detail(),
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
