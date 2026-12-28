//! How the pages with a short list look: the title in its corner, the pause and the keys in the middle.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, LEFT, REFUSED, RIGHT, TEXT, apart, cap, column,
    enamel::Plate,
    friend::{OnlyAlone, spawn_places},
    full_screen, ink, lettering, light_the_row,
    pages::{Pick, Sheet},
    placed,
    pointer::Presses,
    portrait::{MIRROR, Portrait},
    put, row, show, sized_ink,
};
use crate::{
    art::Art,
    choices::{Choice, rows},
    controls::Physical,
    legacy::Legacy,
    menu::{Menu, MenuKind},
    party::Party,
    run::Run,
    stops::BossKind,
    trophies::{Achievement, Trophies, Wear, lair},
    tryout::Try,
    turns::{Others, Place},
    update::{Updater, Version},
    volume::{Dial, LOUDEST, Volume},
};

#[derive(Component)]
pub struct ListPage;

#[derive(Component, Clone, Copy)]
pub enum Word {
    Label(usize),
    SkillDetail,
    SkillAction,
    /// In co-op the clock stops only when everybody pauses.
    Pause,
    /// How loud it is.
    Loudness(Dial),
    /// Whether something is worn.
    Wear(Option<Wear>),
    /// Under the mirror: whose it is, what is marked.
    Mirror,
    /// Whether something is switched on.
    Unhurt,
    /// Beside a row that asks once more.
    Again,
    /// One of the lines about the marked land.
    Promise(usize),
    /// How the call to the others goes.
    News,
    /// How it goes with the newer version.
    Update,
}

/// How much of the newer version is here, or the empty bar behind that.
#[derive(Component)]
pub enum Progress {
    Whole,
    Here,
}

/// One of the bars that show how loud it is, and the step it stands for. A click sets it.
#[derive(Component)]
pub struct Loud(pub Dial, pub u8);

/// The keys, and what they do. Two columns, and each has room for its widest key.
const KEYS: [&[(&[&str], &str)]; 2] = [
    &[
        (&["W", "A", "S", "D"], "Walk"),
        (&["E"], "Use, hold to work"),
        (&[LEFT], "Shoot, or strike"),
        (&[RIGHT], "Strike with the bar"),
        (&["SPACE"], "Dash, in and out"),
        (&["1", "2", "3"], "Weapons"),
        (&["H"], "Whistle at a stop"),
    ],
    &[
        (&["Q"], "Build, or move"),
        (&["TAB"], "Pack"),
        (&["R"], "Load, or turn"),
        (&["F"], "Throw a flare"),
        (&["M"], "Sound on or off"),
        (&["-", "+"], "Cursor size"),
        (&["ESC"], "Pause"),
    ],
];
const KEY_WIDTHS: [f32; 2] = [46.0, 28.0];
const KEY_HEIGHT: f32 = 19.0;
const LABEL_WIDTH: f32 = 92.0;
const PROGRESS_WIDTH: f32 = 164.0;
/// The longest line about a land, so that the page does not change its size from one to the next.
const PROMISE_WIDTH: f32 = 200.0;

pub fn show_lists(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    menu: Res<Menu>,
    run: Res<Run>,
    volume: Res<Volume>,
    party: Res<Party>,
    pictures: Res<Time<Virtual>>,
    (updater, trophies, others): (Res<Updater>, Res<Trophies>, Res<Others>),
    pages: Query<Entity, With<ListPage>>,
    mut picks: Query<(&Pick, &mut Plate)>,
    mut words: Query<(&Word, &mut Text, &mut TextColor, &mut Node)>,
    mut progress: Query<(&Progress, &mut Node), Without<Word>>,
    bars: Query<(&Loud, &Children)>,
    mut colors: Query<&mut BackgroundColor>,
    mut shown: Local<Option<(MenuKind, &'static [Choice], Legacy)>>,
) {
    let wanted = menu.kind.map(|kind| {
        let legacy = Legacy {
            progress: party.personal_progress(&run),
            ..run.legacy
        };
        (kind, rows(kind, &updater, &party), legacy)
    });
    let wanted = wanted.filter(|(_, choices, _)| !choices.is_empty());
    if *shown != wanted {
        *shown = wanted;
        for page in &pages {
            commands.entity(page).despawn();
        }
        if let Some((kind, choices, legacy)) = wanted {
            spawn_list(
                &mut commands,
                &font,
                &art,
                kind,
                choices,
                &legacy,
                &trophies,
            );
        }
        return;
    }
    let Some((_, choices, legacy)) = wanted else {
        return;
    };
    light_the_row(&mut picks, menu.cursor);
    let is_asking = menu.asked_at.is_some();
    let offer = updater
        .offer()
        .map(|version| format!("Update to {version}"));
    let update = updater.news();
    let rank = format!("Legacy    Rank {}", legacy.progress.slots());
    let share = updater.share();
    let promises = match choices.get(menu.cursor) {
        Some(Choice::Land(land)) => land.promises(),
        _ => default(),
    };
    let is_picking = |place: &Place| place.menu.kind == Some(MenuKind::Lands);
    // Whoever has not earned it yet sees it on themselves all the same, and who still has it.
    let mirror = match choices.get(menu.cursor) {
        Some(Choice::Wear(Some(wear))) => match (wear, trophies.can_wear(*wear)) {
            _ if trophies.worn().has(*wear) => (format!("{}, worn", wear.name()), ACCENT),
            (Wear::Cape(boss), false) => (format!("Boss: {}", lair(*boss)), DIM),
            (Wear::Hat(_), false) => (wear.name().into(), DIM),
            (_, true) => (wear.name().into(), TEXT),
        },
        _ => (String::new(), TEXT),
    };
    let host_begins = match others.of(&run).any(is_picking) {
        true => "The host picks a land",
        false => "The host begins",
    };
    for (part, mut node) in &mut progress {
        // Whole pixels, like everything else on the page.
        let width = px((share.unwrap_or(0.0) * PROGRESS_WIDTH).round());
        match part {
            Progress::Whole => show(&mut node, share.is_some()),
            Progress::Here if node.width != width => node.width = width,
            Progress::Here => {}
        }
    }
    for (word, mut text, mut color, mut node) in &mut words {
        let (line, tint) = match *word {
            Word::SkillDetail | Word::SkillAction => {
                let (detail, action) = super::legacy::hint(choices[menu.cursor], legacy.progress);
                if matches!(word, Word::SkillDetail) {
                    (detail, TEXT)
                } else {
                    (action, ACCENT)
                }
            }
            Word::Pause if party.is_together() && !pictures.is_paused() => {
                ("GAME STILL RUNNING", INK)
            }
            Word::Pause => (MenuKind::Pause.title(), INK),
            Word::News => {
                show(&mut node, !party.news().is_empty());
                (party.news(), ACCENT)
            }
            Word::Update => (update.as_str(), TEXT),
            Word::Label(index) => match choices.get(index) {
                Some(choice @ Choice::Update) => {
                    let is_here = index == menu.cursor;
                    let label = offer.as_deref().unwrap_or(choice.label());
                    (label, if is_here { ACCENT } else { TEXT })
                }
                Some(Choice::GiveUp) => {
                    let (action, question) = if party.me != 0 {
                        ("Leave game", "Leave game?")
                    } else if run.pause_ending() == crate::run::Ending::Retired {
                        if party.is_together() {
                            ("Retire crew", "Bank for everyone?")
                        } else {
                            ("Retire", "Bank rewards?")
                        }
                    } else if party.is_together() {
                        ("End round for all", "End round for all?")
                    } else {
                        (Choice::GiveUp.label(), "Really give up?")
                    };
                    if is_asking {
                        (question, REFUSED)
                    } else if index == menu.cursor {
                        (action, ACCENT)
                    } else {
                        (action, TEXT)
                    }
                }
                Some(Choice::Wear(Some(wear))) => {
                    // A head has a row for what it takes, and the mirror says what one gets for it.
                    let label = match wear {
                        Wear::Hat(achievement) => achievement.facts().2,
                        Wear::Cape(_) => wear.name(),
                    };
                    let color = match trophies.can_wear(*wear) {
                        _ if index == menu.cursor => ACCENT,
                        true => TEXT,
                        false => DIM,
                    };
                    (label, color)
                }
                Some(Choice::Begin) if party.me != 0 => (host_begins, DIM),
                Some(Choice::Legacy) => (&*rank, if index == menu.cursor { ACCENT } else { TEXT }),
                Some(choice @ Choice::Skill(perk)) if index != menu.cursor => {
                    let tint = if legacy.progress.equipped(*perk) > 0 {
                        ACCENT
                    } else if legacy.progress.learned(*perk) == 0 {
                        DIM
                    } else {
                        TEXT
                    };
                    (choice.label(), tint)
                }
                Some(choice) if index == menu.cursor => (choice.label(), ACCENT),
                Some(choice) => (choice.label(), TEXT),
                None => continue,
            },
            Word::Promise(index) => (promises[index].as_str(), TEXT),
            Word::Loudness(dial) => (volume.name(dial), TEXT),
            Word::Wear(Some(wear)) if trophies.worn().has(wear) => ("on", ACCENT),
            Word::Wear(_) => ("", TEXT),
            Word::Mirror => (mirror.0.as_str(), mirror.1),
            Word::Unhurt if run.tries.is_unhurt => ("on", ACCENT),
            Word::Unhurt => ("off", DIM),
            Word::Again if is_asking => ("once more", TEXT),
            Word::Again => ("", TEXT),
        };
        put(&mut text, line.into());
        color.set_if_neq(TextColor(tint));
    }
    for (&Loud(dial, step), picture) in &bars {
        let is_on = step <= volume.step(dial);
        let color = if is_on { ACCENT } else { DIM.with_alpha(0.3) };
        for bar in picture {
            if let Ok(mut before) = colors.get_mut(*bar) {
                before.set_if_neq(BackgroundColor(color));
            }
        }
    }
}

fn spawn_list(
    commands: &mut Commands,
    font: &Font,
    art: &Art,
    kind: MenuKind,
    choices: &[Choice],
    legacy: &Legacy,
    trophies: &Trophies,
) {
    let is_in_the_corner = matches!(
        kind,
        MenuKind::Title
            | MenuKind::Lands
            | MenuKind::Friend
            | MenuKind::Call
            | MenuKind::Together
            | MenuKind::Update
            | MenuKind::Sound { in_round: false }
    );
    let room = Node {
        padding: UiRect::all(px(if is_in_the_corner { 10 } else { 0 })),
        justify_content: if is_in_the_corner {
            JustifyContent::FlexEnd
        } else {
            JustifyContent::Center
        },
        align_items: if is_in_the_corner {
            AlignItems::FlexEnd
        } else {
            AlignItems::Center
        },
        ..full_screen()
    };
    let shade = if is_in_the_corner { 0.0 } else { 0.45 };
    commands
        .spawn((
            ListPage,
            room,
            BackgroundColor(Color::srgba(0.01, 0.015, 0.03, shade)),
            GlobalZIndex(1),
        ))
        .with_children(|room| {
            // Keep all four portraits and their controls beside the menu, even on short screens.
            if matches!(kind, MenuKind::Title | MenuKind::Together) {
                spawn_places(room, font);
            }
            let mut page = room.spawn((
                Plate::Page.node(),
                Node {
                    min_width: px(176),
                    padding: UiRect::all(px(14)),
                    ..column(8.0)
                },
            ));
            // A click beside the title does nothing, and one beside the others leaves them.
            if !is_in_the_corner {
                page.insert(Sheet);
            }
            page.with_children(|page| {
                if kind == MenuKind::Legacy {
                    super::legacy::spawn_book(page, font, art, legacy.progress, choices);
                    return;
                }
                spawn_head(page, font, kind, legacy);
                if kind == MenuKind::Controls {
                    spawn_keys(page, font);
                }
                if kind == MenuKind::Trophies {
                    spawn_trophies(page, font, trophies, choices);
                    return;
                }
                // The longest lists would not fit otherwise.
                let (height, gap) = match choices.len() {
                    _ if kind == MenuKind::Lands => (14.0, 1.0),
                    ..8 => (20.0, 2.0),
                    8..10 => (17.0, 2.0),
                    _ => (14.0, 0.0),
                };
                // The long debug pages are two short columns, so every action stays on screen.
                let mut ordered: Vec<_> = choices.iter().enumerate().collect();
                // The one about a newer version is the last one, but stands on top.
                ordered.sort_by_key(|it| *it.1 != Choice::Update);
                if ordered.len() >= 11 {
                    let column_height = ordered.len().div_ceil(2);
                    page.spawn(apart(4.0)).with_children(|columns| {
                        for choices in ordered.chunks(column_height) {
                            columns.spawn(column(0.0)).with_children(|rows| {
                                for &(index, choice) in choices {
                                    spawn_choice(rows, font, index, *choice, height);
                                }
                            });
                        }
                    });
                } else {
                    page.spawn(column(gap)).with_children(|rows| {
                        for (index, choice) in ordered {
                            spawn_choice(rows, font, index, *choice, height);
                        }
                    });
                }
                if kind == MenuKind::Lands {
                    page.spawn(column(2.0)).with_children(|lines| {
                        for index in 0..4 {
                            lines.spawn((
                                Word::Promise(index),
                                lettering(font, "", 1.0, TEXT),
                                Node {
                                    width: px(PROMISE_WIDTH),
                                    min_height: px(9),
                                    ..default()
                                },
                            ));
                        }
                    });
                }
            });
        });
}

fn spawn_head(page: &mut ChildSpawnerCommands, font: &Font, kind: MenuKind, legacy: &Legacy) {
    let is_title = kind == MenuKind::Title;
    page.spawn(row(5.0)).with_children(|head| {
        head.spawn((
            Plate::Sign.node(),
            Node {
                padding: UiRect::axes(px(8), px(if is_title { 0 } else { 1 })),
                ..default()
            },
        ))
        .with_children(|sign| {
            if is_title {
                sign.spawn(sized_ink(font, "SNOWFEAR", 3.0, INK));
            } else if kind == MenuKind::Pause {
                sign.spawn((Word::Pause, ink(font, kind.title(), INK)));
            } else {
                sign.spawn(ink(font, kind.title(), INK));
            }
        });
        let version = Version::here().map(|version| version.to_string());
        // A game that was built at home says which release it comes after.
        let version = version.or_else(|| Some(format!("{} dev", option_env!("SNOWFEAR_AFTER")?)));
        if let Some(version) = version.filter(|_| is_title) {
            head.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            head.spawn((
                lettering(font, &version, 1.0, DIM),
                Node {
                    align_self: AlignSelf::FlexEnd,
                    ..default()
                },
            ));
        }
    });
    if kind == MenuKind::Update {
        spawn_progress(page, font);
        return;
    }
    let lines = match kind {
        MenuKind::Title if legacy.rounds > 0 => {
            vec![(whose_train(legacy), REFUSED), (record(legacy), DIM)]
        }
        MenuKind::Friend if cfg!(target_arch = "wasm32") => {
            vec![("This needs the desktop version.".into(), TEXT)]
        }
        MenuKind::Friend => vec![(
            "Each of you at their own computer. One invites and sends the code. The others \
             copy it and join."
                .into(),
            TEXT,
        )],
        MenuKind::Title | MenuKind::Call | MenuKind::Together => Vec::new(),
        _ => return,
    };
    page.spawn(column(3.0)).with_children(|words| {
        for (line, color) in lines.iter().filter(|(line, _)| !line.is_empty()) {
            words.spawn((
                OnlyAlone,
                lettering(font, line, 1.0, *color),
                Node {
                    max_width: px(164),
                    ..default()
                },
            ));
        }
        words.spawn((
            Word::News,
            lettering(font, "", 1.0, ACCENT),
            Node {
                max_width: px(164),
                ..default()
            },
        ));
    });
}

fn spawn_progress(page: &mut ChildSpawnerCommands, font: &Font) {
    page.spawn((
        Word::Update,
        lettering(font, "", 1.0, TEXT),
        // It may name a long path.
        TextLayout::linebreak(LineBreak::WordOrCharacter),
        Node {
            max_width: px(PROGRESS_WIDTH),
            ..default()
        },
    ));
    page.spawn((
        Progress::Whole,
        BackgroundColor(DIM.with_alpha(0.3)),
        Node {
            width: px(PROGRESS_WIDTH),
            height: px(6),
            ..default()
        },
    ))
    .with_child((
        Progress::Here,
        BackgroundColor(ACCENT),
        Node {
            width: px(0),
            height: percent(100),
            ..default()
        },
    ));
}

fn spawn_choice(
    rows: &mut ChildSpawnerCommands,
    font: &Font,
    index: usize,
    choice: Choice,
    height: f32,
) {
    rows.spawn((
        Pick(index),
        Plate::Row { lit: false }.node(),
        Node {
            min_height: px(height),
            padding: UiRect::axes(px(7), px(if height < 17.0 { 0 } else { 2 })),
            ..row(8.0)
        },
    ))
    .with_children(|line| {
        line.spawn((
            Word::Label(index),
            lettering(font, choice.label(), 1.0, TEXT),
        ));
        line.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        match choice {
            Choice::Loudness(dial) => spawn_loudness(line, font, dial),
            Choice::GiveUp => {
                line.spawn((Word::Again, lettering(font, "", 1.0, TEXT)));
            }
            Choice::KeepGoing | Choice::Back => cap(line, font, "ESC"),
            Choice::Try(Try::Page(MenuKind::Try)) => cap(line, font, "T"),
            Choice::Wear(wear) => {
                line.spawn((Word::Wear(wear), lettering(font, "", 1.0, TEXT)));
            }
            Choice::Try(Try::Unhurt) => {
                line.spawn((Word::Unhurt, lettering(font, "", 1.0, TEXT)));
            }
            _ => {}
        }
    });
}

/// What one can wear on the left, oneself in it in the middle, and what one can achieve on the right.
fn spawn_trophies(
    page: &mut ChildSpawnerCommands,
    font: &Font,
    trophies: &Trophies,
    choices: &[Choice],
) {
    let done = Achievement::ALL.iter().filter(|it| trophies.has(**it));
    let counts = format!(
        "Bosses {} of {}   Achieved {} of {}",
        trophies.fallen_bosses().len(),
        BossKind::ALL.len(),
        done.count(),
        Achievement::ALL.len(),
    );
    page.spawn(lettering(font, &counts, 1.0, DIM));
    page.spawn(row(7.0)).with_children(|sides| {
        sides
            .spawn(Node {
                width: px(100),
                ..column(0.0)
            })
            .with_children(|rows| {
                for (index, choice) in choices.iter().enumerate() {
                    if !matches!(choice, Choice::Wear(Some(Wear::Hat(_)))) {
                        spawn_choice(rows, font, index, *choice, 14.0);
                    }
                }
            });
        sides
            .spawn(Node {
                align_items: AlignItems::Center,
                ..column(3.0)
            })
            .with_children(|middle| {
                middle
                    .spawn((
                        Plate::Socket.node(),
                        Node {
                            width: px(MIRROR.x),
                            height: px(MIRROR.y),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .with_child((
                        Portrait::Mirror,
                        ImageNode::default(),
                        placed(Node::default()),
                    ));
                middle.spawn((Word::Mirror, lettering(font, "", 1.0, TEXT)));
            });
        sides.spawn(column(0.0)).with_children(|lines| {
            for achievement in Achievement::ALL {
                let is_done = trophies.has(achievement);
                let (_, _, takes) = achievement.facts();
                let index = choices
                    .iter()
                    .position(|it| *it == Choice::Wear(Some(Wear::Hat(achievement))));
                lines.spawn(row(4.0)).with_children(|line| {
                    line.spawn((
                        BackgroundColor(if is_done { ACCENT } else { DIM.with_alpha(0.3) }),
                        Node {
                            width: px(5),
                            height: px(5),
                            ..default()
                        },
                    ));
                    // Those that bring something to wear are rows like the capes.
                    if let Some(index) = index {
                        spawn_choice(line, font, index, choices[index], 13.0);
                        return;
                    }
                    line.spawn((
                        lettering(font, takes, 1.0, if is_done { TEXT } else { DIM }),
                        Node {
                            margin: UiRect::axes(px(7), px(1)),
                            ..default()
                        },
                    ));
                });
            }
        });
    });
}

fn spawn_loudness(line: &mut ChildSpawnerCommands, font: &Font, dial: Dial) {
    // Nothing between them, so that no click falls through.
    line.spawn(Node::default()).with_children(|bars| {
        for step in 0..=LOUDEST {
            bars.spawn((
                Loud(dial, step),
                Node {
                    width: px(6),
                    height: px(16),
                    align_items: AlignItems::FlexEnd,
                    ..default()
                },
            ))
            .with_child((
                BackgroundColor(DIM),
                Node {
                    width: px(4),
                    height: px(1 + step),
                    ..default()
                },
            ));
        }
    });
    line.spawn(Node {
        width: px(16),
        ..default()
    })
    .with_child((Word::Loudness(dial), lettering(font, "", 1.0, TEXT)));
}

fn spawn_keys(page: &mut ChildSpawnerCommands, font: &Font) {
    page.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(12),
        ..default()
    })
    .with_children(|sides| {
        for (keys, width) in KEYS.into_iter().zip(KEY_WIDTHS) {
            sides.spawn(column(0.0)).with_children(|side| {
                for (caps, label) in keys {
                    spawn_key(side, font, caps, label, width);
                }
            });
        }
    });
}

fn spawn_key(
    side: &mut ChildSpawnerCommands,
    font: &Font,
    caps: &'static [&'static str],
    label: &str,
    width: f32,
) {
    // The keys to walk with lie as they do under the hand.
    let (above, below) = caps.split_at(usize::from(caps.len() == 4));
    let lines = if above.is_empty() { 1.0 } else { 2.0 };
    side.spawn(Node {
        height: px(KEY_HEIGHT * lines),
        ..row(8.0)
    })
    .with_children(|line| {
        line.spawn(Node {
            width: px(width),
            align_items: AlignItems::Center,
            ..column(2.0)
        })
        .with_children(|picture| {
            for caps in [above, below] {
                if caps.is_empty() {
                    continue;
                }
                picture.spawn(apart(2.0)).with_children(|keys| {
                    for name in caps {
                        if let Some(Physical::Key(key @ (KeyCode::Minus | KeyCode::Equal))) =
                            super::press_of(name)
                        {
                            keys.spawn((Presses(Some(key)), Node::default()))
                                .with_children(|button| cap(button, font, name));
                        } else {
                            cap(keys, font, name);
                        }
                    }
                });
            }
        });
        line.spawn(Node {
            width: px(LABEL_WIDTH),
            ..default()
        })
        .with_child(lettering(font, label, 1.0, TEXT));
    });
}

/// Who waits for the next one on the title page.
fn whose_train(legacy: &Legacy) -> String {
    match legacy.gun {
        Some(gun) => format!(
            "You drive the train behind. You still have the {}.",
            gun.recipe().name()
        ),
        None => "You drive the train behind.".into(),
    }
}

/// How the rounds ended that did not end in the snow.
fn record(legacy: &Legacy) -> String {
    [
        ("Seats taken", legacy.line),
        ("Rounds given up", legacy.given_up),
    ]
    .into_iter()
    .filter(|(_, count)| *count > 0)
    .map(|(name, count)| format!("{name} {count}"))
    .collect::<Vec<_>>()
    .join("   ")
}
