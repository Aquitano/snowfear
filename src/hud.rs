use bevy::{prelude::*, text::FontSmoothing};

use crate::{
    art::{Art, Look},
    effects::Say,
    interact::{Menu, MenuKind, Target, menu_rows, prompts},
    player::Player,
    run::{
        CROSSING_COAL, CROSSING_SECONDS, Destination, Ending, HEATING_SCRAP, Journey, LEG_SECONDS,
        Loot, PLOUGH_SCRAP, Run, Screen,
    },
};

const TEXT: Color = Color::srgb(0.95, 0.91, 0.82);
const DIM: Color = Color::srgb(0.62, 0.66, 0.76);
const ACCENT: Color = Color::srgb(0.97, 0.76, 0.36);
const PANEL: Color = Color::srgba(0.03, 0.04, 0.06, 0.92);
const SHADE: Color = Color::srgba(0.02, 0.035, 0.055, 0.62);
const LINE: f32 = 10.0;
const BAG_SLOTS: usize = 6;

#[derive(Resource)]
pub struct Font(Handle<bevy::text::Font>);

/// Text that a system rewrites.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Readout {
    Coal,
    Scrap,
    Flares,
    Goal,
    Course,
    Message,
    Prompt,
    MenuTitle,
    MenuRow(usize),
    MenuDetail,
}

#[derive(Component)]
pub enum Gauge {
    Warmth,
    WarmthLimit,
    Course,
    Hold,
}

#[derive(Component)]
pub enum Panel {
    Playing,
    Course,
    Message,
    Prompt,
    Goal,
    Menu,
    Hold,
    Title,
    Over,
}

#[derive(Component)]
pub struct BagSlot(usize);

#[derive(Resource, Default)]
pub struct Message {
    line: String,
    left: f32,
}

pub fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<bevy::text::Font>>) {
    let font = bevy::text::Font::from_bytes(
        include_bytes!("../assets/fonts/Jersey10-Regular.ttf").to_vec(),
    );
    commands.insert_resource(Font(fonts.add(font)));
}

fn text(font: &Font, line: &str, lines_high: f32, color: Color) -> impl Bundle {
    (
        Text::new(line),
        TextFont {
            font: font.0.clone().into(),
            font_size: FontSize::Px(LINE * lines_high),
            font_smoothing: FontSmoothing::None,
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::splat(1.0),
            color: Color::srgba(0.02, 0.02, 0.06, 0.9),
        },
    )
}

fn placed(node: Node) -> Node {
    Node {
        position_type: PositionType::Absolute,
        ..node
    }
}

fn bar(width: f32, height: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(height),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.03, 0.08, 0.9)),
    )
}

fn filling(color: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            height: percent(100),
            ..default()
        },
        BackgroundColor(color),
    )
}

pub fn spawn_hud(mut commands: Commands, font: Res<Font>, art: Res<Art>) {
    let font = &*font;
    let full = || {
        placed(Node {
            width: percent(100),
            height: percent(100),
            ..default()
        })
    };

    commands
        .spawn((Panel::Playing, full()))
        .with_children(|hud| {
            hud.spawn((
                placed(Node {
                    top: px(4),
                    left: px(5),
                    padding: UiRect::axes(px(5), px(2)),
                    column_gap: px(4),
                    align_items: AlignItems::Center,
                    ..default()
                }),
                BackgroundColor(SHADE),
            ))
            .with_children(|row| {
                let stores = [
                    (Look::CoalSack, Readout::Coal),
                    (Look::ScrapSack, Readout::Scrap),
                    (Look::FlareStick, Readout::Flares),
                ];
                for (look, readout) in stores {
                    row.spawn((
                        ImageNode::new(art.image(look)),
                        Node {
                            height: px(13),
                            ..default()
                        },
                    ));
                    row.spawn((
                        readout,
                        text(font, "", 1.0, TEXT),
                        Node {
                            margin: UiRect::right(px(6)),
                            ..default()
                        },
                    ));
                }
            });

            hud.spawn((
                Panel::Goal,
                placed(Node {
                    top: px(4),
                    right: px(5),
                    max_width: px(150),
                    padding: UiRect::axes(px(6), px(3)),
                    ..default()
                }),
                BackgroundColor(SHADE),
            ))
            .with_child((
                Readout::Goal,
                text(font, "", 1.0, TEXT),
                TextLayout::justify(Justify::Right),
            ));

            hud.spawn((
                Panel::Course,
                placed(Node {
                    top: px(5),
                    left: percent(50),
                    margin: UiRect::left(px(-50)),
                    width: px(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(1),
                    ..default()
                }),
            ))
            .with_children(|column| {
                column.spawn((Readout::Course, text(font, "", 1.0, TEXT)));
                column
                    .spawn(bar(100.0, 3.0))
                    .with_child((Gauge::Course, filling(ACCENT)));
            });

            hud.spawn((
                placed(Node {
                    bottom: px(4),
                    left: px(5),
                    padding: UiRect::all(px(5)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    ..default()
                }),
                BackgroundColor(SHADE),
            ))
            .with_children(|column| {
                column
                    .spawn(Node {
                        column_gap: px(2),
                        ..default()
                    })
                    .with_children(|row| {
                        for slot in 0..BAG_SLOTS {
                            row.spawn((
                                BagSlot(slot),
                                Node {
                                    width: px(15),
                                    height: px(15),
                                    padding: UiRect::all(px(1)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(PANEL),
                            ))
                            .with_child((
                                ImageNode::new(art.image(Look::CoalSack)),
                                Node {
                                    max_height: px(13),
                                    max_width: px(13),
                                    ..default()
                                },
                            ));
                        }
                    });
                column.spawn(text(font, "Warmth", 1.0, DIM));
                column.spawn(bar(100.0, 5.0)).with_children(|bar| {
                    bar.spawn((Gauge::Warmth, filling(Color::srgb(0.93, 0.48, 0.22))));
                    bar.spawn((Gauge::WarmthLimit, filling(Color::srgb(0.25, 0.32, 0.5))));
                });
            });

            hud.spawn(placed(Node {
                bottom: px(8),
                // Clear of the bag and the warmth bar.
                left: px(120),
                right: px(8),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(3),
                ..default()
            }))
            .with_children(|column| {
                column
                    .spawn((
                        Panel::Message,
                        Node {
                            max_width: px(230),
                            padding: UiRect::axes(px(6), px(3)),
                            ..default()
                        },
                        BackgroundColor(PANEL),
                    ))
                    .with_child((
                        Readout::Message,
                        text(font, "", 1.0, TEXT),
                        TextLayout::justify(Justify::Center),
                    ));
                column
                    .spawn((Panel::Hold, bar(60.0, 3.0)))
                    .with_child((Gauge::Hold, filling(ACCENT)));
                column
                    .spawn((
                        Panel::Prompt,
                        Node {
                            padding: UiRect::axes(px(6), px(3)),
                            ..default()
                        },
                        BackgroundColor(SHADE),
                    ))
                    .with_child((
                        Readout::Prompt,
                        text(font, "", 1.0, ACCENT),
                        TextLayout::justify(Justify::Center),
                    ));
            });

            hud.spawn((
                Panel::Menu,
                placed(Node {
                    top: percent(24),
                    left: percent(50),
                    margin: UiRect::left(px(-105)),
                    width: px(210),
                    padding: UiRect::all(px(8)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    ..default()
                }),
                BackgroundColor(PANEL),
            ))
            .with_children(|menu| {
                menu.spawn((Readout::MenuTitle, text(font, "", 1.0, DIM)));
                for row in 0..4 {
                    menu.spawn((Readout::MenuRow(row), text(font, "", 1.0, TEXT)));
                }
                menu.spawn((
                    Readout::MenuDetail,
                    text(font, "", 1.0, DIM),
                    Node {
                        margin: UiRect::top(px(4)),
                        min_height: px(22),
                        ..default()
                    },
                ));
            });
        });

    commands
        .spawn((
            Panel::Title,
            placed(Node {
                right: px(14),
                bottom: px(12),
                padding: UiRect::all(px(10)),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..default()
            }),
            BackgroundColor(PANEL),
        ))
        .with_children(|title| {
            title.spawn(text(font, "SNOWFEAR", 4.0, TEXT));
            title.spawn(text(
                font,
                "The last warm thing on the line is your train.",
                1.0,
                DIM,
            ));
            title.spawn((
                text(font, "E   Begin", 1.0, ACCENT),
                Node {
                    margin: UiRect::top(px(8)),
                    ..default()
                },
            ));
            title.spawn(text(font, "2   Begin two trips in (for replays)", 1.0, DIM));
            title.spawn(text(
                font,
                "WASD walk   E use   SPACE hit   F flare   Q drop   ESC pause",
                1.0,
                DIM,
            ));
        });

    commands
        .spawn((
            Panel::Over,
            full(),
            BackgroundColor(Color::srgba(0.02, 0.025, 0.06, 0.8)),
        ))
        .with_children(|over| {
            over.spawn((
                text(font, "", 1.0, TEXT),
                TextLayout::justify(Justify::Center),
                placed(Node {
                    top: percent(36),
                    left: percent(50),
                    margin: UiRect::left(px(-120)),
                    width: px(240),
                    justify_content: JustifyContent::Center,
                    ..default()
                }),
                EndingText,
            ));
        });
}

#[derive(Component)]
pub struct EndingText;

pub fn show_panels(
    screen: Res<State<Screen>>,
    menu: Res<Menu>,
    message: Res<Message>,
    target: Res<Target>,
    run: Res<Run>,
    mut panels: Query<(&Panel, &mut Node)>,
) {
    let screen = *screen.get();
    for (panel, mut node) in &mut panels {
        let visible = match panel {
            Panel::Playing => screen == Screen::Playing,
            Panel::Course => matches!(run.journey, Journey::Leg { .. }),
            Panel::Message => message.left > 0.0,
            Panel::Prompt => target.action.is_some() && !menu.is_open(),
            Panel::Goal => !matches!(run.journey, Journey::Leg { .. }) || run.trips == 0,
            Panel::Menu => menu.is_open(),
            Panel::Hold => target.held > 0.0,
            Panel::Title => screen == Screen::Title,
            Panel::Over => screen == Screen::Over,
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

pub fn hear(time: Res<Time>, mut said: MessageReader<Say>, mut message: ResMut<Message>) {
    message.left = (message.left - time.delta_secs()).max(0.0);
    for Say(line) in said.read() {
        *message = Message {
            left: 2.5 + line.len() as f32 * 0.055,
            line: line.clone(),
        };
    }
}

pub fn write_readouts(
    run: Res<Run>,
    menu: Res<Menu>,
    message: Res<Message>,
    target: Res<Target>,
    player: Query<&Player>,
    mut readouts: Query<(&Readout, &mut Text, &mut TextColor), Without<EndingText>>,
    ending: Single<&mut Text, With<EndingText>>,
) {
    let rows = menu
        .kind
        .map(|kind| menu_rows(kind, &run))
        .unwrap_or_default();
    for (readout, mut text, mut color) in &mut readouts {
        let line = match readout {
            Readout::Coal => run.coal.to_string(),
            Readout::Scrap => run.scrap.to_string(),
            Readout::Flares => run.flares.to_string(),
            Readout::Goal => goal(&run, player.single().is_ok_and(|player| player.aboard)),
            Readout::Course => match run.journey {
                Journey::Leg {
                    to: Destination::Stop(stop),
                    ..
                } => stop.name().into(),
                Journey::Leg {
                    to: Destination::Gap,
                    ..
                } => "The Gap".into(),
                _ => String::new(),
            },
            Readout::Message => message.line.clone(),
            Readout::Prompt => match target.action {
                Some(action) if !menu.is_open() => prompts(action, &run)
                    .into_iter()
                    .map(|(key, label)| format!("{key}  {label}"))
                    .collect::<Vec<_>>()
                    .join("     "),
                _ => String::new(),
            },
            Readout::MenuTitle => match menu.kind {
                Some(MenuKind::Routes) => "WHERE TO   (W/S, E, or a number)".into(),
                Some(MenuKind::Bench) => format!("WORKBENCH   {} scrap", run.scrap),
                Some(MenuKind::Pause) => "PAUSED".into(),
                None => String::new(),
            },
            Readout::MenuRow(index) => {
                let Some(row) = rows.get(*index) else {
                    text.0.clear();
                    continue;
                };
                color.0 = match (row.enabled, menu.cursor == *index) {
                    (true, true) => ACCENT,
                    (true, false) => TEXT,
                    (false, _) => Color::srgb(0.42, 0.45, 0.56),
                };
                let marker = if menu.cursor == *index { ">" } else { " " };
                format!("{marker} {}  {}", index + 1, row.label)
            }
            Readout::MenuDetail => rows
                .get(menu.cursor)
                .map_or(String::new(), |row| row.detail.into()),
        };
        if text.0 != line {
            text.0 = line;
        }
    }
    let mut ending = ending.into_inner();
    let line = run
        .ending
        .map_or(String::new(), |ending| last_words(ending, &run));
    if ending.0 != line {
        ending.0 = line;
    }
}

fn goal(run: &Run, aboard: bool) -> String {
    match run.journey {
        _ if !aboard => "Bring back what you can carry. You are freezing out here.".into(),
        Journey::Docked(_) => "Go out by the side door.".into(),
        Journey::Leg { .. } if run.trips == 0 => {
            "Look around, or sleep until you get there.".into()
        }
        Journey::Leg { .. } => String::new(),
        Journey::Rolling if run.trips == 0 => "Choose a stop at the route table.".into(),
        Journey::Rolling if run.cars_open == 1 => {
            format!("Next car: mend the heating, {HEATING_SCRAP} scrap.")
        }
        Journey::Rolling if run.cars_open == 2 && !run.has_key => "Next car: find its key.".into(),
        Journey::Rolling if run.cars_open == 2 => "Next car: you have the key.".into(),
        Journey::Rolling if !run.plough => format!("Mend the plough, {PLOUGH_SCRAP} scrap."),
        Journey::Rolling => format!("Cross the Gap, {CROSSING_COAL} coal."),
    }
}

fn last_words(ending: Ending, run: &Run) -> String {
    let story = match ending {
        Ending::OutOfCoal => {
            "The stove goes out.\nThe train rolls on for a while, because trains do."
        }
        Ending::Taken => "The train keeps its schedule.\nSomebody feeds the stove. It is not you.",
        Ending::CrossedAlone => {
            "You cross the Gap.\nYou count what is yours, twice. It is all there, and nothing else is."
        }
        Ending::CrossedTogether => {
            "You cross the Gap.\nWhen you step down into the snow, two sets of footprints leave the train."
        }
    };
    format!("{story}\n\n{} trips\n\nE   Back to the title", run.trips)
}

pub fn fill_gauges(run: Res<Run>, target: Res<Target>, mut gauges: Query<(&Gauge, &mut Node)>) {
    for (gauge, mut node) in &mut gauges {
        let (left, width) = match gauge {
            Gauge::Warmth => (0.0, run.warmth.max(0.0)),
            Gauge::WarmthLimit => (run.max_warmth(), 100.0 - run.max_warmth()),
            Gauge::Course => match run.journey {
                Journey::Leg {
                    to: Destination::Stop(_),
                    left,
                } => (0.0, 100.0 * (1.0 - left / LEG_SECONDS)),
                Journey::Leg {
                    to: Destination::Gap,
                    left,
                } => (0.0, 100.0 * (1.0 - left / CROSSING_SECONDS)),
                _ => (0.0, 0.0),
            },
            Gauge::Hold => (0.0, target.held.min(1.0) * 100.0),
        };
        node.left = percent(left);
        node.width = percent(width);
    }
}

pub fn fill_bag(
    run: Res<Run>,
    art: Res<Art>,
    mut slots: Query<(&BagSlot, &Children, &mut Node), Without<ImageNode>>,
    mut icons: Query<(&mut ImageNode, &mut Visibility)>,
) {
    for (slot, children, mut node) in &mut slots {
        node.display = if slot.0 < run.bag_size() {
            Display::Flex
        } else {
            Display::None
        };
        let Some((mut icon, mut visibility)) = children
            .first()
            .and_then(|&child| icons.get_mut(child).ok())
        else {
            continue;
        };
        let look = run.bag.get(slot.0).map(|loot| match loot {
            Loot::Coal => Look::CoalSack,
            Loot::Scrap => Look::ScrapSack,
            Loot::Flare => Look::FlareStick,
            Loot::CarKey => Look::CarKey,
        });
        visibility.set_if_neq(if look.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(look) = look {
            icon.image = art.image(look);
        }
    }
}
