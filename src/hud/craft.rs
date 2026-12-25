//! The page with everything that can be made, put up or moved, as icons in groups. What the pointer is
//! on is described beside them, and a click lays it out.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, LEFT, PLAN, REFUSED, TEXT, choice,
    enamel::Plate,
    ink, legend, lettering,
    pack::{column, row, tab},
    pages::{Pick, Sheet},
    placed,
};
use crate::{
    art::{
        Art,
        icons::{Icon, SIDE},
    },
    goal::{Entry, Group, Wish},
    menu::{Menu, MenuKind, MenuRow},
    run::{Loot, Run, Screen},
};

/// The icons, and the words beside them.
const ICONS_WIDE: f32 = 256.0;
const WORDS_WIDE: f32 = 132.0;
const FADED: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);

#[derive(Component)]
pub struct CraftPage;

/// What is written about the thing under the cursor.
#[derive(Component)]
pub struct About;

/// Everything that decides what the page looks like, but the cursor.
type Content = (Vec<Entry>, [u32; 2], Vec<Loot>, Option<Wish>);

pub fn show_craft(
    mut commands: Commands,
    (font, art): (Res<Font>, Res<Art>),
    menu: Res<Menu>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    page: Option<Single<Entity, With<CraftPage>>>,
    abouts: Query<Entity, With<About>>,
    mut picks: Query<(&Pick, &mut Plate)>,
    mut shown: Local<Option<Content>>,
    mut told: Local<Option<usize>>,
) {
    let is_open = menu.kind == Some(MenuKind::Craft) && *screen.get() == Screen::Playing;
    if !is_open {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        (*shown, *told) = (None, None);
        return;
    }
    let content = (
        run.entries(),
        [run.wood, run.scrap],
        run.me.bag.clone(),
        run.goal,
    );
    if shown.as_ref() != Some(&content) {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        spawn_craft(&mut commands, &font, &art, &run, &content.0);
        (*shown, *told) = (Some(content), None);
        return;
    }
    for (pick, mut plate) in &mut picks {
        let lit = pick.0 == menu.cursor;
        plate.set_if_neq(Plate::Row { lit });
    }
    if *told == Some(menu.cursor) {
        return;
    }
    let rows = menu.rows(&run);
    let picked = content.0.get(menu.cursor).zip(rows.get(menu.cursor));
    let (Ok(about), Some((entry, words))) = (abouts.single(), picked) else {
        return;
    };
    *told = Some(menu.cursor);
    commands
        .entity(about)
        .despawn_children()
        .with_children(|about| tell(about, &font, &art, &run, *entry, words));
}

fn spawn_craft(commands: &mut Commands, font: &Font, art: &Art, run: &Run, entries: &[Entry]) {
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
                        let unknown = run.unknown_recipes().len();
                        if unknown > 0 {
                            let line = format!("{unknown} drawings are still out there");
                            head.spawn(lettering(font, &line, 1.0, DIM));
                        }
                    });
                    page.spawn(Node {
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|body| {
                        body.spawn(Node {
                            width: px(ICONS_WIDE),
                            flex_wrap: FlexWrap::Wrap,
                            align_content: AlignContent::FlexStart,
                            column_gap: px(10),
                            row_gap: px(1),
                            ..default()
                        })
                        .with_children(|groups| spawn_groups(groups, font, art, run, entries));
                        body.spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..column()
                        })
                        .with_children(|side| {
                            side.spawn((
                                About,
                                Node {
                                    width: px(WORDS_WIDE),
                                    min_height: px(104),
                                    ..column()
                                },
                            ));
                            choice(side, font, "E", "close", DIM);
                        });
                    });
                });
        });
}

fn spawn_groups(
    groups: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    entries: &[Entry],
) {
    let mut first = 0;
    for group in entries.chunk_by(|a, b| a.group() == b.group()) {
        let title = group[0].group();
        let color = if title == Group::Found { ACCENT } else { DIM };
        groups
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|block| {
                block.spawn(lettering(font, title.title(), 1.0, color));
                block
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        max_width: px(ICONS_WIDE),
                        ..default()
                    })
                    .with_children(|icons| {
                        for (index, entry) in group.iter().enumerate() {
                            spawn_icon(icons, art, run, first + index, *entry);
                        }
                    });
            });
        first += group.len();
    }
}

fn icon_of(entry: Entry, run: &Run) -> Option<Icon> {
    match entry {
        Entry::Found(kind) => Some(kind.icon()),
        Entry::Standing(id) => run.belonging(id).map(|thing| thing.kind.icon()),
        Entry::Wish(wish) => Some(wish.icon()),
    }
}

fn spawn_icon(icons: &mut ChildSpawnerCommands, art: &Art, run: &Run, index: usize, entry: Entry) {
    let Some(icon) = icon_of(entry, run) else {
        return;
    };
    let is_there = match entry {
        Entry::Wish(wish) => wish.is_affordable(run) && !lacks_a_bench(wish, run),
        _ => true,
    };
    // Blue is what is laid out, and yellow what nobody has looked at yet.
    let mark = match entry {
        Entry::Found(_) => Some(ACCENT),
        Entry::Wish(wish) if is_laid_out(wish, run) => Some(PLAN),
        Entry::Wish(wish) if run.is_new(wish) => Some(ACCENT),
        _ => None,
    };
    icons
        .spawn((
            Pick(index),
            Plate::Row { lit: false }.node(),
            Node {
                padding: UiRect::all(px(1)),
                ..default()
            },
        ))
        .with_children(|cell| {
            cell.spawn(ImageNode {
                color: if is_there { Color::WHITE } else { FADED },
                ..ImageNode::new(art.icon(icon))
            });
            if let Some(mark) = mark {
                cell.spawn((
                    BackgroundColor(mark),
                    placed(Node {
                        right: px(2),
                        top: px(2),
                        width: px(4),
                        height: px(4),
                        ..default()
                    }),
                ));
            }
        });
}

/// Name, price, what is missing, and what a click does.
fn tell(
    about: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    entry: Entry,
    words: &MenuRow,
) {
    about.spawn(lettering(font, &words.label, 1.0, ACCENT));
    if let Entry::Wish(wish) = entry {
        let mut missing = Vec::new();
        about
            .spawn(Node {
                height: px(SIDE - 4.0),
                ..row()
            })
            .with_children(|price| {
                for (loot, there, cost) in wish.pieces(run) {
                    if cost == 0 {
                        continue;
                    }
                    let (icon, name) = match loot {
                        Loot::Wood => (Icon::Wood, "wood"),
                        _ => (Icon::Scrap, "scrap"),
                    };
                    let color = if there < cost { REFUSED } else { TEXT };
                    price.spawn(ImageNode::new(art.icon(icon)));
                    price.spawn(lettering(font, &format!("{there}/{cost}"), 1.0, color));
                    if there < cost {
                        missing.push(format!("{} {name}", cost - there));
                    }
                }
            });
        if !missing.is_empty() {
            let line = format!("{} missing", missing.join(", "));
            about.spawn(lettering(font, &line, 1.0, REFUSED));
        }
        if is_laid_out(wish, run) {
            about
                .spawn((
                    Plate::Sign.node(),
                    Node {
                        align_self: AlignSelf::FlexStart,
                        padding: UiRect::horizontal(px(4)),
                        ..default()
                    },
                ))
                .with_child(ink(font, "laid out", INK));
        }
    }
    about.spawn(lettering(font, &words.detail, 1.0, TEXT));
    let (does, color) = match entry {
        Entry::Found(_) => ("put it up".into(), TEXT),
        Entry::Standing(_) => ("move it".into(), TEXT),
        Entry::Wish(Wish::Door) => ("make it the next goal".into(), TEXT),
        Entry::Wish(Wish::Build(kind)) if run.drawn(kind).is_some() => {
            ("move the drawing".into(), TEXT)
        }
        Entry::Wish(Wish::Build(_)) => ("lay it out".into(), TEXT),
        Entry::Wish(Wish::Make(recipe)) => match run.missing_bench(recipe) {
            Some(bench) => (format!("Needs a {}", bench.make().name), REFUSED),
            None => (
                format!("lay it on the {}", recipe.bench().make().name),
                TEXT,
            ),
        },
    };
    legend(about, font, LEFT, &does, color, None);
}

fn lacks_a_bench(wish: Wish, run: &Run) -> bool {
    matches!(wish, Wish::Make(recipe) if run.missing_bench(recipe).is_some())
}

fn is_laid_out(wish: Wish, run: &Run) -> bool {
    match wish {
        Wish::Build(kind) => run.drawn(kind).is_some(),
        Wish::Make(recipe) => run
            .job(recipe.bench())
            .is_some_and(|job| job.recipe == recipe),
        Wish::Door => run.goal == Some(Wish::Door),
    }
}
