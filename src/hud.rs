//! What lies over the picture: instruments, prompts, lines of text and pages.

pub mod course;
pub mod enamel;
pub mod goods;
pub mod pages;
pub mod pointer;
pub mod warmth;

use bevy::{
    prelude::*,
    text::{FontSmoothing, LineHeight},
    window::PrimaryWindow,
};

use crate::{
    art::Art,
    cold::Exposure,
    effects::Say,
    gear::Gear,
    goal::{Goal, goal},
    guest::AT_THE_END,
    interact::{Action, REACH, Target, prompts},
    intro::Opening,
    iso::{Pos, project},
    journey::Blackout,
    menu::Menu,
    mouse::Mouse,
    player::Player,
    run::{Destination, Ending, Journey, LOAD_DRAG, Loot, Run, Screen},
    sky::{clock, part_of_day},
    sound::Volume,
    strangers::HUNTING_SPEED,
    view::{WorldCamera, zoom},
};
use course::{Strip, blank_strip};
use enamel::{CapState, MARKER_SIZE, Plate, marker};
use goods::Goods;
use pointer::Presses;
use warmth::{DIAL_SIZE, Dial, WarmthPanel, air_word, blank_dial};

const TEXT: Color = Color::srgb(0.93, 0.90, 0.82);
const DIM: Color = Color::srgb(0.62, 0.66, 0.70);
const ACCENT: Color = Color::srgb(1.0, 0.80, 0.42);
const REFUSED: Color = Color::srgb(1.0, 0.42, 0.34);
const INK: Color = Color::srgb(0.09, 0.09, 0.11);
/// The letters are drawn on a grid of this many cells for each size of the font. They only stay even
/// if a cell covers whole pixels of the screen.
const CELLS_PER_SIZE: f32 = 1400.0 / 75.0;
const CELLS_PER_LINE: f32 = 20.0;
const BAG_SLOTS: usize = 6;
/// A prompt has at most this many keys.
const PROMPT_SLOTS: usize = 3;
/// Above the instruments in the bottom corners.
const MESSAGES_FROM_BOTTOM: f32 = 56.0;
/// Where there are none, the lines leave the picture free.
const SUBTITLES_FROM_BOTTOM: f32 = 26.0;
const CHANGE_SHOWS: f32 = 3.0;

#[derive(Resource)]
pub struct Font(Handle<bevy::text::Font>);

/// Text of this many times the normal height.
#[derive(Component)]
pub struct Letters(f32);

/// Text that a system rewrites.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Readout {
    Clock,
    Course,
    Goal,
    Air,
    Load,
    Speaker(usize),
    Message(usize),
    Ending,
    Sound,
}

#[derive(Component)]
pub enum Panel {
    /// Everything but the title and the last page.
    Playing,
    /// What the player reads while in control.
    Instruments,
    Course,
    Strip,
    Goal,
    Outside,
    Messages,
    Message(usize),
    Speaker(usize),
    Skip,
    Title,
    Over,
}

#[derive(Component)]
pub struct BagSlot(usize);

/// A picture of a key that goes down with the real one.
#[derive(Component, PartialEq)]
pub struct Cap {
    key: Option<KeyCode>,
    /// Fills up instead of going down.
    is_held: bool,
    is_refused: bool,
}

#[derive(Component, Clone, Copy)]
pub enum PromptPart {
    Whole(usize),
    Hold(usize),
    Cap(usize),
    Filling(usize),
    Letter(usize),
    Label(usize),
}

/// A number that lights up for a while when it changes, so that a theft does not go unnoticed.
#[derive(Component)]
pub struct Tally {
    of: Stock,
    /// Stands here until the number changes, then the change does.
    name: Option<&'static str>,
    known: u32,
    change: i32,
    left: f32,
}

#[derive(Clone, Copy)]
enum Stock {
    Coal,
    Scrap,
    Gear(Gear),
}

/// The icon of a kind of gear on the belt.
#[derive(Component)]
pub struct GearIcon(Gear);

/// Points at the place the goal names.
#[derive(Component)]
pub struct Marker;

/// Lines of text on screen, the newest last.
#[derive(Resource, Default)]
pub struct Message(Vec<(Say, f32)>);

impl Message {
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

const MESSAGE_LINES: usize = 2;

pub fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<bevy::text::Font>>) {
    let font = bevy::text::Font::from_bytes(
        include_bytes!("../assets/fonts/Jersey10-Regular.ttf").to_vec(),
    );
    commands.insert_resource(Font(fonts.add(font)));
}

/// Sizes the interface and its letters for the window.
pub fn fit_window(
    window: Single<&Window, With<PrimaryWindow>>,
    mut ui_scale: ResMut<UiScale>,
    mut letters: Query<(&Letters, &mut TextFont, &mut LineHeight)>,
    mut fitted: Local<(UVec2, f32)>,
) {
    let wanted = (window.physical_size(), window.scale_factor());
    if wanted == *fitted || wanted.0.min_element() == 0 {
        return;
    }
    *fitted = wanted;
    // Letters cannot be drawn at half their grid, so a small window gets larger instruments.
    let zoom = zoom(wanted.0).max(2.0);
    ui_scale.0 = zoom / window.scale_factor();
    let cell = (zoom / 2.0).round() / zoom;
    for (Letters(lines_high), mut font, mut line_height) in &mut letters {
        font.font_size = FontSize::Px(CELLS_PER_SIZE * cell * lines_high);
        *line_height = LineHeight::Px((CELLS_PER_LINE * cell * lines_high).ceil());
    }
}

/// Dark letters for white plates.
fn ink(font: &Font, line: &str, color: Color) -> impl Bundle {
    sized_ink(font, line, 1.0, color)
}

fn sized_ink(font: &Font, line: &str, lines_high: f32, color: Color) -> impl Bundle {
    (
        Letters(lines_high),
        Text::new(line),
        TextFont {
            font: font.0.clone().into(),
            font_smoothing: FontSmoothing::None,
            ..default()
        },
        TextColor(color),
    )
}

fn lettering(font: &Font, line: &str, lines_high: f32, color: Color) -> impl Bundle {
    (
        sized_ink(font, line, lines_high, color),
        TextShadow {
            offset: Vec2::splat(1.0),
            color: Color::srgba(0.02, 0.02, 0.05, 0.9),
        },
    )
}

fn placed(node: Node) -> Node {
    Node {
        position_type: PositionType::Absolute,
        ..node
    }
}

fn full_screen() -> Node {
    placed(Node {
        width: percent(100),
        height: percent(100),
        ..default()
    })
}

fn put(text: &mut Mut<Text>, line: String) {
    if text.0 != line {
        text.0 = line;
    }
}

fn show(node: &mut Mut<Node>, visible: bool) {
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
}

fn cap_node() -> Node {
    Node {
        min_width: px(11),
        padding: UiRect {
            left: px(3),
            right: px(3),
            bottom: px(2),
            ..default()
        },
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn key_of(name: &str) -> Option<KeyCode> {
    match name {
        "E" => Some(KeyCode::KeyE),
        "F" => Some(KeyCode::KeyF),
        "R" => Some(KeyCode::KeyR),
        "G" => Some(KeyCode::KeyG),
        "Q" => Some(KeyCode::KeyQ),
        "M" => Some(KeyCode::KeyM),
        "SPACE" => Some(KeyCode::Space),
        "ESC" => Some(KeyCode::Escape),
        "2" => Some(KeyCode::Digit2),
        _ => None,
    }
}

fn cap(parent: &mut ChildSpawnerCommands, font: &Font, name: &'static str) {
    parent
        .spawn((
            Cap {
                key: key_of(name),
                is_held: false,
                is_refused: false,
            },
            Plate::Cap(CapState::Ready).node(),
            cap_node(),
        ))
        .with_child(ink(font, name, INK));
}

pub fn spawn_hud(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    let font = &*font;
    let dial = images.add(blank_dial());
    let strip = images.add(blank_strip());
    let marker = images.add(marker());
    let goods = Goods::draw(&mut images);

    commands
        .spawn((Panel::Playing, full_screen()))
        .with_children(|hud| {
            hud.spawn((
                Marker,
                ImageNode::new(marker),
                Visibility::Hidden,
                placed(Node {
                    left: percent(50),
                    top: percent(50),
                    width: px(MARKER_SIZE.x),
                    height: px(MARKER_SIZE.y),
                    ..default()
                }),
            ));
            spawn_top(
                hud,
                font,
                [Loot::Coal, Loot::Scrap].map(|loot| goods.icon(loot, &art)),
                strip,
            );
            spawn_messages(hud, font);
            spawn_bottom(hud, font, &art, dial);
            spawn_skip(hud, font);
            pages::spawn_pages(hud, font, &art);
        });
    commands.insert_resource(goods);
    spawn_title(&mut commands, font);
    commands
        .spawn((
            Panel::Over,
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..full_screen()
            },
            BackgroundColor(Color::srgba(0.02, 0.025, 0.05, 0.75)),
        ))
        .with_children(|over| {
            over.spawn((
                Plate::Page.node(),
                Node {
                    max_width: px(300),
                    padding: UiRect::all(px(16)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    ..default()
                },
            ))
            .with_children(|page| {
                page.spawn((
                    Readout::Ending,
                    lettering(font, "", 1.0, TEXT),
                    TextLayout::justify(Justify::Center),
                ));
                choice(page, font, "E", "Back to the title", ACCENT);
            });
        });
}

/// A key and what it does. It can be clicked.
fn choice(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    key: &'static str,
    label: &str,
    color: Color,
) {
    legend(parent, font, key, label, color, key_of(key));
}

fn legend(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    key: &'static str,
    label: &str,
    color: Color,
    presses: Option<KeyCode>,
) {
    parent
        .spawn((
            Presses(presses),
            Node {
                align_items: AlignItems::Center,
                column_gap: px(3),
                ..default()
            },
        ))
        .with_children(|choice| {
            cap(choice, font, key);
            let mut words = choice.spawn(lettering(font, label, 1.0, color));
            if key == "M" {
                words.insert(Readout::Sound);
            }
        });
}

fn spawn_title(commands: &mut Commands, font: &Font) {
    commands
        .spawn((
            Panel::Title,
            Plate::Page.node(),
            placed(Node {
                right: px(10),
                bottom: px(10),
                padding: UiRect::all(px(13)),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            }),
        ))
        .with_children(|title| {
            title
                .spawn(Node {
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Plate::Sign.node(),
                        Node {
                            padding: UiRect::axes(px(8), px(0)),
                            ..default()
                        },
                    ))
                    .with_child(sized_ink(font, "SNOWFEAR", 3.0, INK));
                });
            title.spawn(lettering(
                font,
                "The last warm thing on the line is your train.",
                1.0,
                TEXT,
            ));
            title
                .spawn(Node {
                    column_gap: px(12),
                    ..default()
                })
                .with_children(|row| {
                    choice(row, font, "E", "Begin", ACCENT);
                    choice(row, font, "2", "Begin two trips in, for replays", DIM);
                });
            title
                .spawn(Node {
                    margin: UiRect::top(px(4)),
                    ..default()
                })
                .with_children(|parent| pages::spawn_controls(parent, font));
        });
}

fn spawn_top(
    hud: &mut ChildSpawnerCommands,
    font: &Font,
    [coal, scrap]: [Handle<Image>; 2],
    strip: Handle<Image>,
) {
    let side = |justify_content| Node {
        flex_basis: px(0),
        flex_grow: 1.0,
        justify_content,
        align_items: AlignItems::FlexStart,
        ..default()
    };
    let plate = || Node {
        padding: UiRect::axes(px(7), px(2)),
        column_gap: px(3),
        align_items: AlignItems::Center,
        ..default()
    };
    hud.spawn((
        Panel::Instruments,
        placed(Node {
            top: px(4),
            left: px(4),
            right: px(4),
            column_gap: px(4),
            ..default()
        }),
    ))
    .with_children(|top| {
        top.spawn(side(JustifyContent::FlexStart))
            .with_children(|left| {
                left.spawn((Plate::Steel.node(), plate()))
                    .with_children(|row| {
                        for (icon, name, of) in
                            [(coal, "coal", Stock::Coal), (scrap, "scrap", Stock::Scrap)]
                        {
                            row.spawn((ImageNode::new(icon),));
                            row.spawn((Tally::new(of, None), lettering(font, "", 1.0, TEXT)));
                            row.spawn((
                                Tally::new(of, Some(name)),
                                lettering(font, name, 1.0, DIM),
                                Node {
                                    min_width: px(26),
                                    margin: UiRect::right(px(3)),
                                    ..default()
                                },
                            ));
                        }
                    });
            });
        top.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(1),
            ..default()
        })
        .with_children(|column| {
            column.spawn(Node::default()).with_children(|row| {
                row.spawn((Plate::Steel.node(), plate()))
                    .with_child((Readout::Clock, lettering(font, "", 1.0, TEXT)));
                row.spawn((Panel::Course, Plate::Sign.node(), plate()))
                    .with_child((Readout::Course, ink(font, "", INK)));
            });
            column
                .spawn((Panel::Strip, Node::default()))
                .with_child((Strip, ImageNode::new(strip)));
        });
        top.spawn(side(JustifyContent::FlexEnd))
            .with_children(|right| {
                right
                    .spawn((
                        Panel::Goal,
                        Plate::Ticket.node(),
                        Node {
                            max_width: px(145),
                            padding: UiRect {
                                left: px(8),
                                right: px(6),
                                top: px(2),
                                bottom: px(2),
                            },
                            ..default()
                        },
                    ))
                    .with_child((Readout::Goal, ink(font, "", INK)));
            });
    });
}

fn spawn_messages(hud: &mut ChildSpawnerCommands, font: &Font) {
    hud.spawn((
        Panel::Messages,
        placed(Node {
            left: px(4),
            right: px(4),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2),
            ..default()
        }),
    ))
    .with_children(|column| {
        for line in 0..MESSAGE_LINES {
            column
                .spawn((
                    Panel::Message(line),
                    Presses(None),
                    Plate::Note.node(),
                    Node {
                        max_width: px(260),
                        padding: UiRect::axes(px(7), px(2)),
                        align_items: AlignItems::Center,
                        column_gap: px(5),
                        ..default()
                    },
                ))
                .with_children(|note| {
                    note.spawn((
                        Panel::Speaker(line),
                        Readout::Speaker(line),
                        lettering(font, "", 1.0, ACCENT),
                    ));
                    note.spawn((
                        Readout::Message(line),
                        lettering(font, "", 1.0, TEXT),
                        TextLayout::justify(Justify::Center),
                    ));
                });
        }
    });
}

fn spawn_skip(hud: &mut ChildSpawnerCommands, font: &Font) {
    hud.spawn((
        Panel::Skip,
        Plate::Note.node(),
        placed(Node {
            right: px(4),
            bottom: px(4),
            padding: UiRect::axes(px(5), px(2)),
            ..default()
        }),
    ))
    .with_children(|corner| choice(corner, font, "ESC", "skip", DIM));
}

fn spawn_bottom(hud: &mut ChildSpawnerCommands, font: &Font, art: &Art, dial: Handle<Image>) {
    const BELT_WIDTH: f32 = 72.0;
    hud.spawn((
        Panel::Instruments,
        placed(Node {
            bottom: px(4),
            left: px(4),
            right: px(4),
            align_items: AlignItems::FlexEnd,
            column_gap: px(4),
            ..default()
        }),
    ))
    .with_children(|bottom| {
        bottom
            .spawn(Node {
                min_width: px(BELT_WIDTH),
                flex_shrink: 0.0,
                align_items: AlignItems::FlexEnd,
                column_gap: px(2),
                ..default()
            })
            .with_children(|left| {
                left.spawn((WarmthPanel, Node::default())).with_child((
                    Dial,
                    ImageNode::new(dial),
                    Node {
                        width: px(DIAL_SIZE),
                        height: px(DIAL_SIZE),
                        ..default()
                    },
                ));
                left.spawn((
                    Panel::Outside,
                    Plate::Steel.node(),
                    Node {
                        padding: UiRect::axes(px(6), px(1)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(1),
                        ..default()
                    },
                ))
                .with_children(|column| spawn_bag(column, font));
            });
        bottom
            .spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(3),
                row_gap: px(2),
                ..default()
            })
            .with_children(|row| {
                for slot in 0..PROMPT_SLOTS {
                    spawn_prompt(row, font, slot);
                }
            });
        bottom
            .spawn((
                Plate::Steel.node(),
                Node {
                    width: px(BELT_WIDTH),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(6), px(3)),
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
            ))
            .with_children(|belt| {
                for gear in Gear::ALL {
                    spawn_gear(belt, font, art, gear);
                }
            });
    });
}

fn spawn_bag(column: &mut ChildSpawnerCommands, font: &Font) {
    column.spawn((Readout::Air, lettering(font, "", 1.0, TEXT)));
    column
        .spawn(Node {
            column_gap: px(1),
            ..default()
        })
        .with_children(|row| {
            for slot in 0..BAG_SLOTS {
                row.spawn((
                    BagSlot(slot),
                    Plate::Socket.node(),
                    Node {
                        width: px(16),
                        height: px(16),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_child((
                    ImageNode::default(),
                    Node {
                        max_height: px(13),
                        max_width: px(13),
                        ..default()
                    },
                ));
            }
        });
    column.spawn((Readout::Load, lettering(font, "", 1.0, DIM)));
}

fn spawn_gear(belt: &mut ChildSpawnerCommands, font: &Font, art: &Art, gear: Gear) {
    belt.spawn((
        Presses(Some(gear.key())),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(1),
            ..default()
        },
    ))
    .with_children(|column| {
        column
            .spawn((
                Plate::Socket.node(),
                Node {
                    width: px(18),
                    height: px(18),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|socket| {
                socket.spawn((
                    GearIcon(gear),
                    ImageNode::new(art.image(gear.look())),
                    Node {
                        max_height: px(15),
                        max_width: px(15),
                        ..default()
                    },
                ));
                socket.spawn((
                    Tally::new(Stock::Gear(gear), None),
                    lettering(font, "", 1.0, TEXT),
                    placed(Node {
                        right: px(1),
                        bottom: px(-3),
                        ..default()
                    }),
                ));
            });
        cap(column, font, gear.key_name());
    });
}

fn spawn_prompt(row: &mut ChildSpawnerCommands, font: &Font, slot: usize) {
    row.spawn((
        PromptPart::Whole(slot),
        Presses(None),
        Plate::Note.node(),
        Node {
            padding: UiRect::axes(px(5), px(2)),
            max_width: percent(100),
            align_items: AlignItems::Center,
            column_gap: px(3),
            ..default()
        },
    ))
    .with_children(|prompt| {
        prompt.spawn((PromptPart::Hold(slot), lettering(font, "hold", 1.0, DIM)));
        prompt
            .spawn((
                PromptPart::Cap(slot),
                Cap {
                    key: None,
                    is_held: false,
                    is_refused: false,
                },
                Plate::Cap(CapState::Ready).node(),
                cap_node(),
            ))
            .with_children(|cap| {
                cap.spawn((
                    PromptPart::Filling(slot),
                    placed(Node {
                        left: px(1),
                        top: px(1),
                        bottom: px(3),
                        width: px(0),
                        ..default()
                    }),
                    BackgroundColor(Color::srgb(0.94, 0.55, 0.16)),
                ));
                cap.spawn((PromptPart::Letter(slot), ink(font, "", INK)));
            });
        prompt.spawn((PromptPart::Label(slot), lettering(font, "", 1.0, TEXT)));
    });
}

pub fn show_panels(
    screen: Res<State<Screen>>,
    message: Res<Message>,
    run: Res<Run>,
    menu: Res<Menu>,
    opening: Res<Opening>,
    player: Query<&Player>,
    mut panels: Query<(&Panel, &mut Node)>,
) {
    let screen = *screen.get();
    let outside = player.single().is_ok_and(|player| !player.aboard);
    for (panel, mut node) in &mut panels {
        let visible = match panel {
            Panel::Playing => matches!(screen, Screen::Opening | Screen::Playing),
            Panel::Instruments => screen == Screen::Playing,
            Panel::Course => !matches!(run.journey, Journey::Rolling),
            Panel::Strip => matches!(run.journey, Journey::Leg { .. }),
            Panel::Messages => {
                let bottom = match screen {
                    Screen::Opening => px(SUBTITLES_FROM_BOTTOM),
                    _ => px(MESSAGES_FROM_BOTTOM),
                };
                if node.bottom != bottom {
                    node.bottom = bottom;
                }
                !menu.is_open()
            }
            Panel::Message(line) => *line < message.0.len(),
            Panel::Speaker(line) => message
                .0
                .get(*line)
                .is_some_and(|(said, _)| said.speaker.is_some()),
            Panel::Skip => screen == Screen::Opening && opening.can_be_skipped(),
            Panel::Goal => !menu.is_open() && goal(&run, !outside) != Goal::default(),
            Panel::Outside => outside,
            Panel::Title => screen == Screen::Title,
            Panel::Over => screen == Screen::Over,
        };
        show(&mut node, visible);
    }
}

/// A new line pushes the one before it up and cuts its time short, but does not swallow it.
pub fn hear(time: Res<Time>, mut said: MessageReader<Say>, mut message: ResMut<Message>) {
    let lines = &mut message.0;
    for (_, left) in lines.iter_mut() {
        *left -= time.delta_secs();
    }
    lines.retain(|(_, left)| *left > 0.0);
    for say in said.read() {
        lines.retain(|(other, _)| other != say);
        for (_, left) in lines.iter_mut() {
            *left = left.min(2.5);
        }
        lines.push((say.clone(), 2.0 + say.line.len() as f32 * 0.05));
        let old = lines.len().saturating_sub(MESSAGE_LINES);
        lines.drain(..old);
    }
}

pub fn write_readouts(
    run: Res<Run>,
    message: Res<Message>,
    exposure: Res<Exposure>,
    volume: Res<Volume>,
    player: Query<&Player>,
    mut readouts: Query<(&Readout, &mut Text, &mut TextColor)>,
) {
    let aboard = player.single().is_ok_and(|player| player.aboard);
    for (readout, mut text, mut color) in &mut readouts {
        let line = match *readout {
            Readout::Clock => format!("{} {}", clock(run.hour), part_of_day(run.hour)),
            Readout::Goal => goal(&run, aboard).line,
            Readout::Course => match run.journey {
                Journey::Leg {
                    to: Destination::Stop(stop),
                    ..
                }
                | Journey::Docked(stop) => stop.name().to_uppercase(),
                Journey::Leg {
                    to: Destination::Gap,
                    ..
                } => "THE GAP".into(),
                Journey::Rolling => String::new(),
            },
            Readout::Sound if volume.muted => "sound off".into(),
            Readout::Sound => "sound on".into(),
            Readout::Air => air_word(exposure.air).into(),
            Readout::Load => {
                let drag = LOAD_DRAG * run.bag.len() as f32;
                let speed = run.walking_speed();
                color.set_if_neq(TextColor(if speed < HUNTING_SPEED { REFUSED } else { DIM }));
                match (100.0 * drag / (speed + drag)).round() {
                    0.0 => "Bag is empty".into(),
                    share => format!("Load: {share}% slower"),
                }
            }
            Readout::Speaker(line) => {
                match message.0.get(line).and_then(|(said, _)| said.speaker) {
                    Some(speaker) => speaker.into(),
                    None => continue,
                }
            }
            Readout::Message(line) => {
                let is_newest = line + 1 == message.0.len();
                color.set_if_neq(TextColor(if is_newest { TEXT } else { DIM }));
                match message.0.get(line) {
                    Some((said, _)) => said.line.clone(),
                    None => continue,
                }
            }
            Readout::Ending => run
                .ending
                .map_or(String::new(), |ending| last_words(ending, &run)),
        };
        put(&mut text, line);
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
    let guest = match ending {
        Ending::CrossedAlone | Ending::CrossedTogether if run.guest.is_aboard() => {
            format!("\n{AT_THE_END}")
        }
        _ => String::new(),
    };
    format!("{story}{guest}\n\n{} trips", run.trips)
}

pub fn offer_prompts(
    target: Res<Target>,
    mouse: Res<Mouse>,
    run: Res<Run>,
    menu: Res<Menu>,
    blackout: Res<Blackout>,
    mut parts: Query<(
        &PromptPart,
        &mut Node,
        Option<&mut Text>,
        Option<&mut TextColor>,
        Option<&mut Cap>,
        Option<&mut Presses>,
    )>,
) {
    let is_far = mouse.far.is_some();
    let mut prompts = if menu.is_open() || blackout.is_running() {
        Vec::new()
    } else {
        prompts(mouse.far.as_ref().unwrap_or(&target), &run)
    };
    if is_far {
        prompts.truncate(1);
    }
    for (part, mut node, text, color, cap, presses) in &mut parts {
        let (PromptPart::Whole(slot)
        | PromptPart::Hold(slot)
        | PromptPart::Cap(slot)
        | PromptPart::Filling(slot)
        | PromptPart::Letter(slot)
        | PromptPart::Label(slot)) = *part;
        let prompt = prompts.get(slot);
        if let PromptPart::Whole(_) = part {
            show(&mut node, prompt.is_some());
            if let Some(mut presses) = presses {
                let key = prompt.filter(|_| !is_far).map(|prompt| prompt.key);
                presses.set_if_neq(Presses(key));
            }
        }
        let Some(prompt) = prompt else { continue };
        match part {
            PromptPart::Whole(_) => {}
            PromptPart::Hold(_) => show(&mut node, prompt.is_held),
            PromptPart::Cap(_) => {
                if let Some(mut cap) = cap {
                    cap.set_if_neq(Cap {
                        key: Some(prompt.key),
                        is_held: prompt.is_held,
                        is_refused: prompt.is_refused || is_far,
                    });
                }
            }
            PromptPart::Filling(_) => {
                let share = if target.held_by == Some(prompt.key) {
                    target.held.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let width = percent(share * 85.0);
                if node.width != width {
                    node.width = width;
                }
            }
            PromptPart::Letter(_) => {
                let name = match prompt.key {
                    KeyCode::Space => "SPACE",
                    KeyCode::KeyF => "F",
                    _ => "E",
                };
                if let Some(mut text) = text {
                    put(&mut text, name.into());
                }
            }
            PromptPart::Label(_) => {
                if let (Some(mut text), Some(mut color)) = (text, color) {
                    put(&mut text, prompt.label.clone());
                    color.set_if_neq(TextColor(if prompt.is_refused || is_far {
                        DIM
                    } else {
                        TEXT
                    }));
                }
            }
        }
    }
}

impl Cap {
    fn state(&self, keys: &ButtonInput<KeyCode>, is_hovered: bool) -> CapState {
        let is_down = self
            .key
            .is_some_and(|key| keys.pressed(key) || keys.just_pressed(key));
        match self {
            Cap {
                is_refused: true, ..
            } => CapState::Dead,
            Cap { is_held: false, .. } if is_down => CapState::Down,
            _ if is_hovered => CapState::Hovered,
            _ => CapState::Ready,
        }
    }
}

impl Tally {
    fn new(of: Stock, name: Option<&'static str>) -> Self {
        Self {
            of,
            name,
            known: 0,
            change: 0,
            left: 0.0,
        }
    }
}

pub fn count_stock(
    time: Res<Time>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    mut tallies: Query<(&mut Tally, &mut Text, &mut TextColor)>,
    mut icons: Query<(&GearIcon, &mut ImageNode)>,
) {
    let is_playing = *screen.get() == Screen::Playing;
    for (mut tally, mut text, mut color) in &mut tallies {
        let now = match tally.of {
            Stock::Coal => run.coal,
            Stock::Scrap => run.scrap,
            Stock::Gear(gear) => run.count(gear),
        };
        if !is_playing {
            tally.left = 0.0;
        } else if now != tally.known {
            tally.change = now as i32 - tally.known as i32;
            tally.left = CHANGE_SHOWS;
        } else if tally.left > 0.0 {
            tally.left -= time.delta_secs();
        }
        if tally.known != now {
            tally.known = now;
        }
        let is_fresh = tally.left > 0.0;
        put(
            &mut text,
            match tally.name {
                None => now.to_string(),
                Some(_) if is_fresh => format!("{:+}", tally.change),
                Some(name) => name.into(),
            },
        );
        color.set_if_neq(TextColor(match tally.change {
            _ if !is_fresh && (now == 0 || tally.name.is_some()) => DIM,
            _ if !is_fresh => TEXT,
            ..0 => REFUSED,
            _ => ACCENT,
        }));
    }
    for (GearIcon(gear), mut icon) in &mut icons {
        let tint = if run.count(*gear) > 0 {
            Color::WHITE
        } else {
            Color::srgba(0.6, 0.65, 0.75, 0.4)
        };
        if icon.color != tint {
            icon.color = tint;
        }
    }
}

pub fn fill_bag(
    run: Res<Run>,
    art: Res<Art>,
    goods: Res<Goods>,
    mut slots: Query<(&BagSlot, &Children, &mut Node)>,
    mut icons: Query<(&mut ImageNode, &mut Visibility)>,
) {
    for (slot, children, mut node) in &mut slots {
        show(&mut node, slot.0 < run.bag_size());
        let Some((mut icon, mut visibility)) = children
            .first()
            .and_then(|&child| icons.get_mut(child).ok())
        else {
            continue;
        };
        let loot = run.bag.get(slot.0);
        visibility.set_if_neq(if loot.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(image) = loot.map(|loot| goods.icon(*loot, &art))
            && icon.image != image
        {
            icon.image = image;
        }
    }
}

/// Keeps the marker over the place the goal names, or at the edge of the screen on the way there.
pub fn point_out(
    time: Res<Time<Real>>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    menu: Res<Menu>,
    ui_scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Transform, With<WorldCamera>>,
    player: Query<(&Player, &Pos)>,
    places: Query<(&Action, &Pos)>,
    marker: Single<(&mut UiTransform, &mut Visibility), With<Marker>>,
) {
    let (mut transform, mut visibility) = marker.into_inner();
    let place = player.single().ok().and_then(|(player, from)| {
        let place = goal(&run, player.aboard).place?;
        let (_, at) = places.iter().find(|(action, _)| **action == place)?;
        let is_wanted = *screen.get() == Screen::Playing && !menu.is_open();
        (is_wanted && at.tile.distance(from.tile) > REACH).then_some((place, at))
    });
    visibility.set_if_neq(if place.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let Some((action, at)) = place else {
        return;
    };
    let above = match action {
        Action::RouteTable => 28.0,
        Action::Board => 48.0,
        Action::StepOut => 14.0,
        _ => 42.0,
    };
    let offset = project(at.tile, at.height + above) - camera.translation.truncate();
    let canvas_pixel = zoom(window.physical_size()) / window.scale_factor();
    let wanted = Vec2::new(offset.x, -offset.y) * canvas_pixel / ui_scale.0;
    let half = window.size() / ui_scale.0 / 2.0;
    let (min, max) = (
        Vec2::new(12.0, 38.0) - half,
        half - Vec2::new(12.0, MESSAGES_FROM_BOTTOM),
    );
    let shown = wanted.clamp(min, max);
    let beyond = wanted - shown;
    let quarter_turns = match beyond {
        Vec2 { x: 0.0, y: 0.0.. } => 0.0,
        Vec2 { x, y } if x.abs() > y.abs() => -x.signum(),
        Vec2 { y: 0.0.., .. } => 0.0,
        _ => 2.0,
    };
    let rotation = Rot2::radians(quarter_turns * std::f32::consts::FRAC_PI_2);
    let pulse = ((time.elapsed_secs() * 5.0).sin() * 1.5).round();
    let place = (shown - MARKER_SIZE.as_vec2() / 2.0).round() + Vec2::new(0.0, pulse);
    let translation = Val2::px(place.x, place.y);
    if transform.translation != translation || transform.rotation != rotation {
        transform.translation = translation;
        transform.rotation = rotation;
    }
}
