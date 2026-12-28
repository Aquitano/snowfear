//! The pages on which something is chosen to be made: what one puts up with one's own hands, and one for
//! each station with only its own recipes. What the pointer is on is described beside them.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, LEFT, PLAN, REFUSED, TEXT, apart, backdrop, choice, column,
    enamel::Plate, ink, legend, lettering, light_the_row, pack::tab, padded, pages::Pick, row,
    spawn_sheet,
};
use crate::{
    art::{
        Art,
        icons::{Icon, SIDE},
    },
    goal::{Entry, Group, Page, Wish},
    learn::Recipe,
    menu::{Menu, MenuKind, MenuRow, RIVETS},
    run::{Job, Loot, Person, Run, Screen},
    train::{Compartment, Kind},
};

/// The rows, and the words beside them.
const ROWS_WIDE: f32 = Group::Found.columns() as f32 * (SIDE + 2.0) + 8.0;
const WORDS_WIDE: f32 = 136.0;
const FADED: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);

#[derive(Component)]
pub struct CraftPage;

/// What is written about the thing under the cursor.
#[derive(Component)]
pub struct About;

/// Everything that decides what the page looks like, but the cursor.
type Content = (
    Page,
    Vec<Entry>,
    [u32; 2],
    Vec<Loot>,
    Option<Wish>,
    Vec<(usize, Vec<Option<Job>>, Vec<Recipe>)>,
);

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
    let open = menu.kind.and_then(MenuKind::page);
    let Some(open) = open.filter(|_| *screen.get() == Screen::Playing) else {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        (*shown, *told) = (None, None);
        return;
    };
    let content = (
        open,
        run.entries(open),
        [run.wood, run.scrap],
        run.me.bag.clone(),
        run.me.goal,
        run.taken()
            .filter_map(|who| {
                run.person(who)
                    .map(|person| (who, person.jobs.to_vec(), person.made.clone()))
            })
            .collect(),
    );
    if shown.as_ref() != Some(&content) {
        if let Some(page) = page {
            commands.entity(*page).despawn();
        }
        spawn_craft(&mut commands, &font, &art, &run, open, &content.1);
        (*shown, *told) = (Some(content), None);
        return;
    }
    light_the_row(&mut picks, menu.cursor);
    if *told == Some(menu.cursor) {
        return;
    }
    let rows = menu.rows(&run);
    let picked = content.1.get(menu.cursor).zip(rows.get(menu.cursor));
    let (Ok(about), Some((entry, words))) = (abouts.single(), picked) else {
        return;
    };
    *told = Some(menu.cursor);
    commands
        .entity(about)
        .despawn_children()
        .with_children(|about| tell(about, &font, &run, *entry, words));
}

fn spawn_craft(
    commands: &mut Commands,
    font: &Font,
    art: &Art,
    run: &Run,
    page: Page,
    entries: &[Entry],
) {
    let sheet = Node {
        max_width: percent(99),
        padding: UiRect::all(px(10)),
        ..column(3.0)
    };
    spawn_sheet(commands, (CraftPage, backdrop()), sheet, |sheet| {
        sheet
            .spawn(row(5.0))
            .with_children(|head| spawn_head(head, font, run, page));
        sheet.spawn(apart(9.0)).with_children(|body| {
            body.spawn(Node {
                width: px(ROWS_WIDE),
                ..column(3.0)
            })
            .with_children(|groups| {
                spawn_groups(groups, font, art, run, page, entries);
            });
            body.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..column(3.0)
            })
            .with_children(|side| {
                side.spawn((
                    About,
                    Node {
                        width: px(WORDS_WIDE),
                        min_height: px(104),
                        ..column(3.0)
                    },
                ));
                choice(side, font, "ESC", "close", DIM);
            });
        });
    });
}

/// What the page is called, and in which car it stands.
fn spawn_head(head: &mut ChildSpawnerCommands, font: &Font, run: &Run, page: Page) {
    let Page::Station(kind) = page else {
        tab(head, font, "BUILD", true);
        tab(head, font, "PACK", false);
        return;
    };
    head.spawn((Plate::Sign.node(), padded(6.0, 1.0)))
        .with_child(ink(font, &kind.make().title.to_uppercase(), INK));
    let place = kind.home().unwrap_or(Compartment::Living).room().title;
    head.spawn(lettering(font, place, 1.0, DIM));
    let unknown = run.unknown_recipes().len();
    if kind == Kind::Stand && unknown > 0 {
        let line = format!("{unknown} drawings are still out there");
        head.spawn(lettering(font, &line, 1.0, DIM));
    }
}

fn spawn_groups(
    groups: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    page: Page,
    entries: &[Entry],
) {
    if entries.is_empty() {
        let line = match page {
            Page::Build => "Nothing to put up now. What you find out there comes here.",
            Page::Station(_) => "You have made all of it.",
        };
        groups.spawn(lettering(font, line, 1.0, DIM));
        return;
    }
    let mut first = 0;
    for group in entries.chunk_by(|a, b| a.group() == b.group()) {
        let title = group[0].group();
        let is_strip = title.columns() > 1;
        // One can read the names of a few things, but what has been found can be many.
        groups.spawn(lettering(
            font,
            title.title(),
            1.0,
            if is_strip { ACCENT } else { DIM },
        ));
        groups
            .spawn(Node {
                flex_direction: match is_strip {
                    true => FlexDirection::Row,
                    false => FlexDirection::Column,
                },
                flex_wrap: FlexWrap::Wrap,
                max_width: px(ROWS_WIDE),
                ..default()
            })
            .with_children(|rows| {
                for (index, entry) in group.iter().enumerate() {
                    spawn_entry(rows, font, art, run, first + index, *entry);
                }
            });
        first += group.len();
    }
}

fn spawn_entry(
    rows: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    index: usize,
    entry: Entry,
) {
    let wish = match entry {
        Entry::Found(kind) | Entry::Wish(Wish::Build(kind @ Kind::Appliance(_))) => {
            let tint = match entry {
                Entry::Wish(w) if is_laid_out(w, run) => PLAN,
                Entry::Wish(w) if !w.is_affordable(run) => FADED,
                _ => Color::WHITE,
            };
            rows.spawn((
                Pick(index),
                Plate::Row { lit: false }.node(),
                Node {
                    padding: UiRect::all(px(1)),
                    ..default()
                },
            ))
            .with_child(ImageNode {
                color: tint,
                ..ImageNode::new(art.icon(kind.make().icon))
            });
            return;
        }
        Entry::Wish(wish) => wish,
    };
    let is_there = wish.is_affordable(run);
    // Blue is what is laid out, and yellow what nobody has looked at yet.
    let color = match is_there {
        _ if is_laid_out(wish, run) => PLAN,
        _ if run.is_new(wish) => ACCENT,
        true => TEXT,
        false => DIM,
    };
    rows.spawn((
        Pick(index),
        Plate::Row { lit: false }.node(),
        Node {
            width: px(ROWS_WIDE),
            height: px(SIDE + 2.0),
            padding: UiRect::axes(px(3), px(1)),
            ..row(5.0)
        },
    ))
    .with_children(|cells| {
        cells.spawn(ImageNode {
            color: if is_there { Color::WHITE } else { FADED },
            ..ImageNode::new(art.icon(wish.icon(run)))
        });
        cells.spawn(lettering(font, &wish.name(run), 1.0, color));
        cells.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        for (loot, there, cost) in wish.pieces(run) {
            if cost == 0 {
                continue;
            }
            let color = if there < cost { REFUSED } else { TEXT };
            cells.spawn(lettering(font, &cost.to_string(), 1.0, color));
            cells.spawn(ImageNode::new(art.icon(icon_of(loot))));
        }
    });
}

fn icon_of(loot: Loot) -> Icon {
    match loot {
        Loot::Wood => Icon::Wood,
        _ => Icon::Scrap,
    }
}

/// Name, what is missing, and what a click does.
fn tell(about: &mut ChildSpawnerCommands, font: &Font, run: &Run, entry: Entry, words: &MenuRow) {
    about.spawn(lettering(font, &words.label, 1.0, ACCENT));
    about.spawn(lettering(font, &words.detail, 1.0, TEXT));
    if let Entry::Wish(wish) = entry {
        if let Wish::Build(Kind::Appliance(land)) = wish {
            let price = wish.cost(run);
            about.spawn(lettering(
                font,
                &format!(
                    "{}   ·   {} wood   {} scrap",
                    land.name(),
                    price.wood,
                    price.scrap
                ),
                1.0,
                DIM,
            ));
        }
        let missing: Vec<String> = wish
            .pieces(run)
            .into_iter()
            .filter(|(_, there, cost)| there < cost)
            .map(|(loot, there, cost)| {
                let name = if loot == Loot::Wood { "wood" } else { "scrap" };
                format!("{} {name}", cost - there)
            })
            .collect();
        if !missing.is_empty() {
            let line = format!("{} missing", missing.join(", "));
            about.spawn(lettering(font, &line, 1.0, REFUSED));
        }
        if let Wish::Make(recipe) = wish
            && let Some(line) = who_else(run, recipe)
        {
            about.spawn(lettering(font, &line, 1.0, DIM));
        }
        if is_laid_out(wish, run) {
            let word = match wish {
                Wish::Make(_) => "begun",
                _ => "placed",
            };
            about
                .spawn((
                    Plate::Sign.node(),
                    Node {
                        align_self: AlignSelf::FlexStart,
                        padding: UiRect::horizontal(px(4)),
                        ..default()
                    },
                ))
                .with_child(ink(font, word, INK));
        }
    }
    let does = match entry {
        Entry::Found(_) => "put it up".into(),
        Entry::Wish(Wish::Build(kind)) if run.drawn(kind).is_some() => "move the drawing".into(),
        Entry::Wish(Wish::Build(Kind::Appliance(_))) => "hang in a warm car".into(),
        Entry::Wish(Wish::Make(Recipe::Rivets)) => format!("file {RIVETS} rounds"),
        Entry::Wish(Wish::Make(_)) => "make it".into(),
        Entry::Wish(_) => "place it".into(),
    };
    legend(about, font, LEFT, &does, TEXT, None);
}

/// Who else is making one or has one. There is often only enough for one of them.
fn who_else(run: &Run, recipe: Recipe) -> Option<String> {
    let those = |is_so: &dyn Fn(&Person) -> bool| -> Vec<usize> {
        let others = run.taken().filter(|who| *who != run.turn());
        others
            .filter(|who| run.person(*who).is_some_and(is_so))
            .collect()
    };
    let makes = |it: &Person| {
        it.job(recipe.bench())
            .is_some_and(|job| job.recipe == recipe)
    };
    let (making, having) = (those(&makes), those(&|it| it.has_made(recipe)));
    let (who, one, many) = match making.is_empty() {
        false => (making, "is making", "are making"),
        true => (having, "has", "have"),
    };
    let does = if who.len() > 1 { many } else { one };
    (!who.is_empty()).then(|| format!("The {} {does} one.", run.names(&who)))
}

fn is_laid_out(wish: Wish, run: &Run) -> bool {
    match wish {
        Wish::Build(kind) => run.drawn(kind).is_some(),
        Wish::Make(recipe) => run
            .job(recipe.bench())
            .is_some_and(|job| job.recipe == recipe),
        Wish::Car => false,
    }
}
