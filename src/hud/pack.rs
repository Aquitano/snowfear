//! The page of the pack: everything there is as pictures in a grid, the weapons with their parts, and
//! the quick slots.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, REFUSED, TEXT, cap, choice,
    enamel::Plate,
    goods::Goods,
    ink, item_look, lettering,
    pages::{Pick, Sheet},
    placed,
};
use crate::{
    arms::{Held, Item},
    art::{Art, Look},
    menu::{Menu, MenuKind, Pocket},
    run::{Run, SLOTS, Screen},
};

const CELL: Vec2 = Vec2::new(36.0, 31.0);
const COLUMNS: usize = 5;

#[derive(Component)]
pub struct PackPage;

/// What is written about the thing under the cursor.
#[derive(Component)]
pub struct About;

/// Everything that decides what the page looks like, but the cursor.
type Content = (Vec<Pocket>, Vec<Held>, [Option<Item>; SLOTS], usize);

pub fn show_pack(
    mut commands: Commands,
    (font, art, goods): (Res<Font>, Res<Art>, Res<Goods>),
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
    let content = (
        pockets.clone(),
        run.me.guns.clone(),
        run.me.slots,
        run.me.hand,
    );
    if shown.as_ref() != Some(&content) {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        spawn_pack(&mut commands, &font, &art, &goods, &run, &content);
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

fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(5),
        ..default()
    }
}

fn column() -> Node {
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
    goods: &Goods,
    run: &Run,
    (pockets, guns, slots, hand): &Content,
) {
    let first_gun = pockets.len() - guns.len();
    commands
        .spawn((
            PackPage,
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
                        padding: UiRect::all(px(11)),
                        ..column()
                    },
                ))
                .with_children(|page| {
                    page.spawn(row()).with_children(|head| {
                        tab(head, font, "PACK", true);
                        tab(head, font, "RECIPES", false);
                        let carried = match run.me.bag.len() {
                            0 => String::new(),
                            carried => format!("Bag {carried} of {}", run.bag_size()),
                        };
                        head.spawn(lettering(font, &carried, 1.0, DIM));
                    });
                    page.spawn(Node {
                        column_gap: px(10),
                        ..default()
                    })
                    .with_children(|body| {
                        body.spawn(column()).with_children(|left| {
                            let things = &pockets[..first_gun];
                            let cells = things.len().next_multiple_of(COLUMNS).max(COLUMNS * 2);
                            for line in 0..cells / COLUMNS {
                                left.spawn(Node {
                                    column_gap: px(3),
                                    ..default()
                                })
                                .with_children(|cells| {
                                    for index in line * COLUMNS..(line + 1) * COLUMNS {
                                        let thing = things.get(index);
                                        spawn_cell(cells, font, art, goods, run, index, thing);
                                    }
                                });
                            }
                            spawn_slots(left, font, art, slots, *hand);
                        });
                        body.spawn(column()).with_children(|right| {
                            right.spawn(lettering(font, "Weapons", 1.0, DIM));
                            if guns.is_empty() {
                                right.spawn((
                                    lettering(
                                        font,
                                        "Only the bar, on the right button.",
                                        1.0,
                                        TEXT,
                                    ),
                                    Node {
                                        width: px(140),
                                        ..default()
                                    },
                                ));
                            }
                            for (index, held) in guns.iter().enumerate() {
                                let slot = slots
                                    .iter()
                                    .position(|slot| *slot == Some(Item::Gun(held.gun)));
                                spawn_gun(right, font, art, first_gun + index, held, slot);
                            }
                        });
                    });
                    page.spawn((
                        About,
                        Node {
                            min_height: px(40),
                            width: px(COLUMNS as f32 * (CELL.x + 3.0) + 160.0),
                            ..column()
                        },
                    ));
                    page.spawn(Node {
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|hints| {
                        choice(hints, font, "E", "take in hand, fit part", DIM);
                        choice(hints, font, "1", "to", DIM);
                        choice(hints, font, "3", "put into slot", DIM);
                        choice(hints, font, "D", "recipes", DIM);
                        choice(hints, font, "TAB", "close", DIM);
                    });
                });
        });
}

pub fn tab(head: &mut ChildSpawnerCommands, font: &Font, name: &str, is_open: bool) {
    let node = Node {
        padding: UiRect::axes(px(6), px(1)),
        ..default()
    };
    if is_open {
        head.spawn((Plate::Sign.node(), node))
            .with_child(ink(font, name, INK));
    } else {
        head.spawn((Plate::Note.node(), node))
            .with_child(lettering(font, name, 1.0, DIM));
    }
}

fn picture(art: &Art, goods: &Goods, pocket: Pocket) -> Handle<Image> {
    match pocket {
        Pocket::Goods(loot, ..) => goods.icon(loot, art),
        _ => art.image(pocket.look()),
    }
}

fn spawn_cell(
    cells: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    goods: &Goods,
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
        padding: UiRect::new(px(2), px(2), px(3), px(0)),
        ..default()
    };
    let Some(pocket) = pocket else {
        cells.spawn((Plate::Socket.node(), node));
        return;
    };
    cells
        .spawn((Pick(index), Plate::Row { lit: false }.node(), node))
        .with_children(|cell| {
            cell.spawn((
                ImageNode::new(picture(art, goods, *pocket)),
                Node {
                    max_width: px(26),
                    max_height: px(17),
                    ..default()
                },
            ));
            let (count, color) = match *pocket {
                Pocket::Goods(_, 0, stored) => (stored.to_string(), TEXT),
                Pocket::Goods(_, carried, stored) => (format!("{stored}+{carried}"), ACCENT),
                Pocket::Item(Item::Flare) => (run.me.flares.to_string(), TEXT),
                Pocket::Part(_) => ("loose".into(), ACCENT),
                Pocket::Item(_) | Pocket::Worn(_) => (String::new(), TEXT),
            };
            cell.spawn(lettering(font, &count, 1.0, color));
        });
}

fn spawn_slots(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    slots: &[Option<Item>; SLOTS],
    hand: usize,
) {
    parent
        .spawn(Node {
            margin: UiRect::top(px(4)),
            ..row()
        })
        .with_children(|line| {
            line.spawn(lettering(font, "Quick slots", 1.0, DIM));
            for (index, item) in slots.iter().enumerate() {
                cap(line, font, ["1", "2", "3"][index]);
                let plate = if index == hand {
                    Plate::Row { lit: true }
                } else {
                    Plate::Socket
                };
                line.spawn((
                    plate.node(),
                    Node {
                        width: px(30),
                        height: px(16),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|place| {
                    if let Some(item) = item {
                        place.spawn((
                            ImageNode::new(art.image(item_look(*item))),
                            Node {
                                max_width: px(26),
                                max_height: px(12),
                                ..default()
                            },
                        ));
                    }
                });
            }
        });
}

fn spawn_gun(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    index: usize,
    held: &Held,
    slot: Option<usize>,
) {
    parent
        .spawn((
            Pick(index),
            Plate::Row { lit: false }.node(),
            Node {
                width: px(150),
                padding: UiRect::axes(px(5), px(2)),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            },
        ))
        .with_children(|line| {
            line.spawn(column()).with_children(|side| {
                let name = match slot {
                    Some(slot) => format!("{}  {}", slot + 1, held.gun.name()),
                    None => held.gun.name().into(),
                };
                side.spawn(lettering(font, &name, 1.0, TEXT));
                side.spawn(ImageNode::new(art.image(Look::Gun(held.gun))));
            });
            line.spawn(Node {
                column_gap: px(2),
                ..default()
            })
            .with_children(|places| {
                for part in held.parts {
                    places
                        .spawn((
                            Plate::Socket.node(),
                            Node {
                                width: px(20),
                                height: px(20),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_children(|place| {
                            if let Some(part) = part {
                                place.spawn((
                                    ImageNode::new(art.image(Look::Fitting(part))),
                                    Node {
                                        max_width: px(16),
                                        max_height: px(16),
                                        ..default()
                                    },
                                ));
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
