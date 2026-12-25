//! The page of the pack: everything there is as pictures in a grid, and the weapons with their parts
//! and the keys they lie on.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, LEFT, REFUSED, TEXT, cap, choice,
    enamel::Plate,
    ink, legend, lettering,
    pages::{Pick, Sheet},
    placed,
    pointer::Presses,
};
use crate::{
    arms::{Held, Item, Part},
    art::{Art, icons::SIDE},
    menu::{Menu, MenuKind, Pocket},
    run::{Run, SLOTS, Screen},
};

const CELL: Vec2 = Vec2::new(34.0, 39.0);
const COLUMNS: usize = 5;

#[derive(Component)]
pub struct PackPage;

/// What is written about the thing under the cursor.
#[derive(Component)]
pub struct About;

/// Everything that decides what the page looks like, but the cursor.
type Content = (Vec<Pocket>, Vec<Held>, [Option<Item>; SLOTS]);

pub fn show_pack(
    mut commands: Commands,
    (font, art): (Res<Font>, Res<Art>),
    menu: Res<Menu>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    page: Option<Single<Entity, With<PackPage>>>,
    abouts: Query<(Entity, Option<&Children>), With<About>>,
    mut picks: Query<(&Pick, &mut Plate)>,
    mut shown: Local<Option<Content>>,
    mut told: Local<Option<(usize, Option<Held>)>>,
) {
    let is_open = menu.kind == Some(MenuKind::Pack) && *screen.get() == Screen::Playing;
    if !is_open {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        *shown = None;
        *told = None;
        return;
    }
    let pockets = run.pockets();
    let content = (pockets.clone(), run.me.guns.clone(), run.me.slots);
    if shown.as_ref() != Some(&content) {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        spawn_pack(&mut commands, &font, &art, &run, &content);
        *shown = Some(content);
        *told = None;
        return;
    }
    for (pick, mut plate) in &mut picks {
        let lit = pick.0 == menu.cursor;
        plate.set_if_neq(Plate::Row { lit });
    }
    let wanted = (menu.cursor, run.me.gun());
    if *told == Some(wanted) {
        return;
    }
    let (Ok((about, _)), Some(pocket)) = (abouts.single(), pockets.get(menu.cursor)) else {
        return;
    };
    *told = Some(wanted);
    commands
        .entity(about)
        .despawn_children()
        .with_children(|about| tell(about, &font, &run, *pocket));
}

pub fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(5),
        ..default()
    }
}

pub fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(3),
        ..default()
    }
}

fn spawn_pack(
    commands: &mut Commands,
    font: &Font,
    art: &Art,
    run: &Run,
    (pockets, guns, slots): &Content,
) {
    // The bar comes before the guns.
    let first_weapon = pockets.len() - guns.len() - 1;
    commands
        .spawn((
            PackPage,
            placed(Node {
                width: percent(100),
                height: percent(100),
                // The world goes on behind it, so the warmth stays in sight.
                padding: UiRect::left(px(super::WARMTH_SIZE.x as f32 + 6.0)),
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
                        max_width: percent(100),
                        padding: UiRect::axes(px(9), px(11)),
                        ..column()
                    },
                ))
                .with_children(|page| {
                    page.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        ..row()
                    })
                    .with_children(|head| {
                        tab(head, font, "BUILD", false);
                        tab(head, font, "PACK", true);
                        let carried = match run.me.bag.len() {
                            0 => String::new(),
                            carried => format!("Bag {carried} of {}", run.bag_size()),
                        };
                        head.spawn(lettering(font, &carried, 1.0, DIM));
                        legend(head, font, LEFT, "take or fit", DIM, None);
                        choice(head, font, "1", "to", DIM);
                        choice(head, font, "3", "slot", DIM);
                        choice(head, font, "TAB", "close", DIM);
                    });
                    // The weapons go below the things where there is no room beside them.
                    page.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(8),
                        row_gap: px(6),
                        ..default()
                    })
                    .with_children(|body| {
                        body.spawn(column()).with_children(|left| {
                            let things = &pockets[..first_weapon];
                            let cells = things.len().next_multiple_of(COLUMNS).max(COLUMNS * 2);
                            for line in 0..cells / COLUMNS {
                                left.spawn(Node {
                                    column_gap: px(3),
                                    ..default()
                                })
                                .with_children(|cells| {
                                    for index in line * COLUMNS..(line + 1) * COLUMNS {
                                        let thing = things.get(index);
                                        spawn_cell(cells, font, art, run, index, thing);
                                    }
                                });
                            }
                        });
                        let tight = Node {
                            row_gap: px(0),
                            ..column()
                        };
                        body.spawn(tight).with_children(|right| {
                            let slot_of =
                                |item: Item| slots.iter().position(|slot| *slot == Some(item));
                            let slot = slot_of(Item::Bar);
                            spawn_weapon(right, font, art, first_weapon, Item::Bar, &[], slot);
                            for (index, held) in guns.iter().enumerate() {
                                let gun = Item::Gun(held.gun);
                                let row = first_weapon + 1 + index;
                                spawn_weapon(right, font, art, row, gun, &held.parts, slot_of(gun));
                            }
                        });
                    });
                    page.spawn((
                        About,
                        Node {
                            min_height: px(40),
                            width: px(COLUMNS as f32 * (CELL.x + 3.0) + 133.0),
                            max_width: percent(100),
                            ..column()
                        },
                    ));
                });
        });
}

/// One of the two pages that lie behind each other. A click on the other one opens it.
pub fn tab(head: &mut ChildSpawnerCommands, font: &Font, name: &str, is_open: bool) {
    let node = Node {
        padding: UiRect::axes(px(6), px(1)),
        ..default()
    };
    if is_open {
        head.spawn((Plate::Sign.node(), node))
            .with_child(ink(font, name, INK));
    } else {
        let key = if name == "PACK" {
            KeyCode::Tab
        } else {
            KeyCode::KeyE
        };
        head.spawn((Presses(Some(key)), Plate::Note.node(), node))
            .with_child(lettering(font, name, 1.0, DIM));
    }
}

fn spawn_cell(
    cells: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    index: usize,
    pocket: Option<&Pocket>,
) {
    let node = Node {
        width: px(CELL.x),
        height: px(CELL.y),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::new(px(2), px(2), px(2), px(1)),
        ..default()
    };
    let Some(pocket) = pocket else {
        cells.spawn((Plate::Socket.node(), node));
        return;
    };
    cells
        .spawn((Pick(index), Plate::Row { lit: false }.node(), node))
        .with_children(|cell| {
            cell.spawn(ImageNode::new(art.icon(pocket.icon())));
            let (count, color) = match *pocket {
                Pocket::Goods(_, 0, stored) => (stored.to_string(), TEXT),
                Pocket::Goods(_, carried, stored) => (format!("{stored}+{carried}"), ACCENT),
                Pocket::Flares => (run.me.flares.to_string(), TEXT),
                Pocket::Part(_) => ("loose".into(), ACCENT),
                Pocket::Item(_) | Pocket::Worn(_) => (String::new(), TEXT),
            };
            cell.spawn(lettering(font, &count, 1.0, color));
        });
}

fn spawn_weapon(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    index: usize,
    weapon: Item,
    parts: &[Option<Part>],
    slot: Option<usize>,
) {
    parent
        .spawn((
            Pick(index),
            Plate::Row { lit: false }.node(),
            Node {
                width: px(128),
                padding: UiRect::axes(px(5), px(0)),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            },
        ))
        .with_children(|line| {
            line.spawn(row()).with_children(|side| {
                side.spawn(Node {
                    width: px(12),
                    ..default()
                })
                .with_children(|key| {
                    if let Some(slot) = slot {
                        cap(key, font, ["1", "2", "3"][slot]);
                    }
                });
                side.spawn(ImageNode::new(art.icon(weapon.into())));
            });
            line.spawn(Node {
                column_gap: px(2),
                ..default()
            })
            .with_children(|places| {
                for part in parts.iter().copied() {
                    places
                        .spawn((
                            Plate::Socket.node(),
                            Node {
                                width: px(SIDE + 2.0),
                                height: px(SIDE + 2.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_children(|place| {
                            if let Some(part) = part {
                                place.spawn(ImageNode::new(art.icon(part.into())));
                            }
                        });
                }
            });
        });
}

/// The words about a thing. A gun is held against the one in the hand.
fn tell(about: &mut ChildSpawnerCommands, font: &Font, run: &Run, pocket: Pocket) {
    about.spawn(lettering(font, pocket.name(), 1.0, ACCENT));
    about.spawn(lettering(font, pocket.about(), 1.0, TEXT));
    let Pocket::Item(Item::Gun(gun)) = pocket else {
        return;
    };
    let Some(held) = run.me.guns.iter().find(|held| held.gun == gun) else {
        return;
    };
    let mine = held.marks();
    let other = run
        .me
        .gun()
        .filter(|other| other.gun != gun)
        .map(|other| other.marks());
    about
        .spawn(Node {
            column_gap: px(12),
            ..default()
        })
        .with_children(|line| {
            for (name, value, against) in [
                ("Harm", mine.harm, other.as_ref().map(|other| other.harm)),
                (
                    "Shots a second",
                    mine.speed,
                    other.as_ref().map(|other| other.speed),
                ),
                ("Reach", mine.reach, other.as_ref().map(|other| other.reach)),
                (
                    "Holds",
                    mine.holds as f32,
                    other.as_ref().map(|other| other.holds as f32),
                ),
            ] {
                line.spawn(Node {
                    column_gap: px(4),
                    ..default()
                })
                .with_children(|figure| {
                    let value_text = short(value);
                    figure.spawn(lettering(font, &format!("{name} {value_text}"), 1.0, DIM));
                    let Some(against) = against else { return };
                    let better = value - against;
                    if better.abs() > 0.05 {
                        let sign = if better > 0.0 { "+" } else { "-" };
                        let color = if better > 0.0 { ACCENT } else { REFUSED };
                        let line = format!("{sign}{}", short(better.abs()));
                        figure.spawn(lettering(font, &line, 1.0, color));
                    }
                });
            }
        });
}

/// Without a fraction once it is large.
fn short(value: f32) -> String {
    if value >= 10.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}
