//! The page with everything that can be made, put up or moved. A click lays it out.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, LEFT, REFUSED, TEXT, choice,
    enamel::Plate,
    goods::Goods,
    ink, legend, lettering,
    pack::{column, row, tab},
    pages::{Pick, Sheet},
    placed,
};
use crate::{
    art::Art,
    goal::{Entry, Group, Line, Wish},
    menu::{LINES, Menu, MenuKind, MenuRow},
    run::{Loot, Run, Screen},
};

const HALF: f32 = 192.0;
/// Room for a number like 14/14.
const NUMBER: f32 = 26.0;
const PICTURE: Vec2 = Vec2::new(24.0, 14.0);

#[derive(Component)]
pub struct CraftPage;

#[derive(Component)]
pub struct About;

/// Everything that decides what the page looks like, but the cursor.
type Content = ([Vec<Line>; 2], [usize; 2], [u32; 2], Option<Wish>);

pub fn show_craft(
    mut commands: Commands,
    (font, art, goods): (Res<Font>, Res<Art>, Res<Goods>),
    menu: Res<Menu>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    page: Option<Single<Entity, With<CraftPage>>>,
    mut abouts: Query<(&mut Text, &mut TextColor), With<About>>,
    mut picks: Query<(&Pick, &mut Plate)>,
    mut shown: Local<Option<Content>>,
) {
    let is_open = menu.kind == Some(MenuKind::Craft) && *screen.get() == Screen::Playing;
    if !is_open {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        *shown = None;
        return;
    }
    let content = (
        run.page(),
        menu.first_lines(),
        [run.wood, run.scrap],
        run.goal,
    );
    if shown.as_ref() != Some(&content) {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        spawn_craft(&mut commands, &font, &art, &goods, &run, &menu, &content);
        *shown = Some(content);
        return;
    }
    for (pick, mut plate) in &mut picks {
        let lit = pick.0 == menu.cursor;
        plate.set_if_neq(Plate::Row { lit });
    }
    let Some(entry) = run.entries().get(menu.cursor).copied() else {
        return;
    };
    for (mut text, mut color) in &mut abouts {
        let (line, is_short) = about(entry, &menu, &run);
        super::put(&mut text, line);
        color.set_if_neq(TextColor(if is_short { ACCENT } else { TEXT }));
    }
}

/// What it is for, and what is missing for it.
fn about(entry: Entry, menu: &Menu, run: &Run) -> (String, bool) {
    let rows = menu.rows(run);
    let detail = rows
        .get(menu.cursor)
        .map_or(String::new(), |row| row.detail.clone());
    let Entry::Wish(wish) = entry else {
        return (detail, false);
    };
    let missing: Vec<String> = wish
        .pieces(run)
        .into_iter()
        .filter(|(_, there, cost)| there < cost)
        .map(|(loot, there, cost)| {
            let what = if loot == Loot::Wood { "wood" } else { "scrap" };
            format!("{} {what}", cost - there)
        })
        .collect();
    match missing.is_empty() {
        true => (detail, false),
        false => (format!("{detail}\nMissing: {}.", missing.join(", ")), true),
    }
}

fn spawn_craft(
    commands: &mut Commands,
    font: &Font,
    art: &Art,
    goods: &Goods,
    run: &Run,
    menu: &Menu,
    (halves, tops, _, goal): &Content,
) {
    let rows = menu.rows(run);
    commands
        .spawn((
            CraftPage,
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
                        max_width: percent(99),
                        padding: UiRect::all(px(10)),
                        ..column()
                    },
                ))
                .with_children(|page| {
                    page.spawn(row()).with_children(|head| {
                        tab(head, font, "BUILD", true);
                        tab(head, font, "PACK", false);
                        for (loot, count) in [(Loot::Wood, run.wood), (Loot::Scrap, run.scrap)] {
                            head.spawn(ImageNode::new(goods.icon(loot, art)));
                            head.spawn(lettering(font, &count.to_string(), 1.0, TEXT));
                        }
                    });
                    page.spawn(Node {
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|body| {
                        for (lines, top) in halves.iter().zip(tops) {
                            body.spawn(Node {
                                width: px(HALF),
                                flex_shrink: 1.0,
                                min_height: px(LINES as f32 * 15.0),
                                row_gap: px(1),
                                ..column()
                            })
                            .with_children(|half| {
                                for line in lines.iter().skip(*top).take(LINES) {
                                    match *line {
                                        Line::Heading(group) => {
                                            spawn_heading(half, font, art, goods, group);
                                        }
                                        Line::Row(index, entry) => {
                                            let is_goal = matches!(entry, Entry::Wish(wish) if Some(wish) == *goal);
                                            spawn_line(half, font, art, run, index, entry, &rows[index], is_goal);
                                        }
                                    }
                                }
                                let below = lines.len().saturating_sub(top + LINES);
                                let more = match (*top, below) {
                                    (0, 0) => return,
                                    (0, below) => format!("{below} more below"),
                                    (above, 0) => format!("{above} more above"),
                                    (above, below) => format!("{above} above, {below} below"),
                                };
                                half.spawn(lettering(font, &more, 1.0, ACCENT));
                            });
                        }
                    });
                    page.spawn((
                        About,
                        lettering(font, "", 1.0, TEXT),
                        Node {
                            min_height: px(28),
                            max_width: px(2.0 * HALF),
                            ..default()
                        },
                    ));
                    page.spawn(Node {
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|hints| {
                        legend(hints, font, LEFT, "take it", DIM, None);
                        choice(hints, font, "TAB", "pack", DIM);
                        choice(hints, font, "E", "close", DIM);
                    });
                });
        });
}

fn spawn_heading(
    half: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    goods: &Goods,
    group: Group,
) {
    let color = if group == Group::Found { ACCENT } else { DIM };
    half.spawn(Node {
        height: px(14),
        padding: UiRect::horizontal(px(3)),
        ..row()
    })
    .with_children(|line| {
        line.spawn(lettering(font, group.title(), 1.0, color));
        if matches!(group, Group::Found | Group::Standing) {
            return;
        }
        line.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        for loot in [Loot::Wood, Loot::Scrap] {
            line.spawn(Node {
                width: px(NUMBER),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_child(ImageNode::new(goods.icon(loot, art)));
        }
    });
}

fn spawn_line(
    half: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    index: usize,
    entry: Entry,
    words: &MenuRow,
    is_goal: bool,
) {
    let is_new = match entry {
        Entry::Found(_) => true,
        Entry::Wish(wish) => run.is_new(wish),
        _ => false,
    };
    let color = match words.enabled {
        false => DIM,
        true if is_new => ACCENT,
        true => TEXT,
    };
    half.spawn((
        Pick(index),
        Plate::Row { lit: false }.node(),
        Node {
            height: px(15),
            padding: UiRect::horizontal(px(3)),
            ..row()
        },
    ))
    .with_children(|line| {
        if let Some(look) = words.look {
            line.spawn(Node {
                width: px(PICTURE.x),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_child((
                ImageNode::new(art.image(look)),
                Node {
                    max_width: px(PICTURE.x),
                    max_height: px(PICTURE.y),
                    ..default()
                },
            ));
        }
        line.spawn(lettering(font, &words.label, 1.0, color));
        if is_goal && is_laid_out(entry, run) {
            line.spawn(Plate::Sign.node())
                .with_child(ink(font, " laid out ", INK));
        }
        line.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        let Entry::Wish(wish) = entry else { return };
        if let Wish::Make(recipe) = wish
            && let Some(bench) = run.missing_bench(recipe)
        {
            let line_there = format!("Needs a {}", bench.make().name);
            line.spawn(lettering(font, &line_there, 1.0, REFUSED));
            return;
        }
        for (_, there, cost) in wish.pieces(run) {
            let (number, color) = match cost {
                0 => (String::new(), DIM),
                _ if there < cost => (format!("{there}/{cost}"), REFUSED),
                _ => (format!("{there}/{cost}"), TEXT),
            };
            line.spawn(Node {
                width: px(NUMBER),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_child(lettering(font, &number, 1.0, color));
        }
    });
}

fn is_laid_out(entry: Entry, run: &Run) -> bool {
    match entry {
        Entry::Wish(Wish::Build(kind)) => run.drawn(kind).is_some(),
        Entry::Wish(Wish::Make(recipe)) => run
            .job(recipe.bench())
            .is_some_and(|job| job.recipe == recipe),
        _ => false,
    }
}
