//! What lies over the picture: instruments, prompts, lines of text and pages.
//!
//! One player has the whole lower edge. Two have a corner each, in which everything belongs to them.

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
    controls::{Button, Controls, Device},
    effects::Say,
    gear::Gear,
    goal::{Goal, goal},
    interact::{Action, REACH, Target, prompts},
    iso::{Pos, project},
    journey::Blackout,
    menu::Menu,
    player::{Mate, Player, other_than},
    run::{Destination, Ending, Journey, LOAD_DRAG, Loot, NAMES, Run, Screen},
    sky::{clock, part_of_day},
    strangers::HUNTING_SPEED,
    view::{Views, WorldCamera, zoom},
};
use course::{Strip, blank_strip};
use enamel::{CapState, MARKER_SIZE, Plate, marker};
use goods::Goods;
use pages::PageSide;
use pointer::Presses;
use warmth::{DIAL_SIZE, Dial, WarmthPanel, air_word, blank_dial};

const TEXT: Color = Color::srgb(0.93, 0.90, 0.82);
const DIM: Color = Color::srgb(0.62, 0.66, 0.70);
const ACCENT: Color = Color::srgb(1.0, 0.80, 0.42);
const REFUSED: Color = Color::srgb(1.0, 0.42, 0.34);
const INK: Color = Color::srgb(0.09, 0.09, 0.11);
/// The names of the two players have the colours of their coats.
const COATS: [Color; 2] = [Color::srgb(0.96, 0.72, 0.34), Color::srgb(0.42, 0.86, 0.82)];
/// The letters are drawn on a grid of this many cells for each size of the font. They only stay even
/// if a cell covers whole pixels of the screen.
const CELLS_PER_SIZE: f32 = 1400.0 / 75.0;
const CELLS_PER_LINE: f32 = 20.0;
const BAG_SLOTS: usize = 6;
/// A prompt has at most this many keys.
const PROMPT_SLOTS: usize = 3;
/// Above the instruments in the bottom corners.
const MESSAGES_FROM_BOTTOM: f32 = 56.0;
const CHANGE_SHOWS: f32 = 3.0;
/// Two of these and a gap fit next to each other in every window.
const CORNER_WIDTH: Val = Val::Vw(48.4);
const BESIDE_A_PAGE: Val = Val::Vw(39.0);
/// As much as a page and its borders cover.
const BEHIND_A_PAGE: Val = Val::Vw(59.0);
/// More slots than this make a second row. Two bags fit between two dials.
const SLOTS_IN_A_CORNER: usize = 4;
/// Below the instruments at the top.
const SHARED_MESSAGES_FROM_TOP: f32 = 46.0;
/// How close to the line between two views a marker comes.
const MARKER_FROM_LINE: f32 = 14.0;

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
    Air(usize),
    Load,
    Message(Channel, usize),
    Ending,
}

#[derive(Component)]
pub enum Panel {
    Playing,
    /// The lower edge for one player.
    Alone,
    /// The corners and the shared lines for two.
    Together,
    Course,
    Strip,
    Goal,
    Outside(usize),
    Message(Channel, usize),
    Title,
    Over,
}

/// Who hears a line of text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Channel {
    Everybody,
    Only(usize),
}

/// What makes room for the page of one of two players.
#[derive(Component)]
pub enum Movable {
    /// The warmth, bag and belt of a player.
    Corner(usize),
    /// In a corner. The first thing in it is at the edge of the screen.
    Row(usize),
    /// A line of text, and how wide it gets without a page next to it.
    Line(Val),
    /// The lines for both.
    SharedLines,
}

#[derive(Component)]
pub struct BagSlot {
    who: usize,
    slot: usize,
}

/// A picture of a key that goes down with the real one.
#[derive(Component, PartialEq)]
pub struct Cap {
    key: Option<KeyCode>,
    /// Down on a gamepad, which has no key.
    is_down: bool,
    /// Fills up instead of going down.
    is_held: bool,
    is_refused: bool,
}

/// On a cap whose letter depends on what the player holds in their hands.
#[derive(Component, Clone, Copy)]
pub struct Shows {
    /// Without one, whoever has a page open.
    who: Option<usize>,
    what: Shown,
    /// A click on it presses the key.
    is_clickable: bool,
}

#[derive(Clone, Copy)]
pub enum Shown {
    Walk,
    Press(Button),
    /// Leaves a page.
    Back,
}

/// The parts of a prompt of one player.
#[derive(Component, Clone, Copy)]
pub struct Prompted {
    who: usize,
    slot: usize,
    part: PromptPart,
}

#[derive(Clone, Copy)]
enum PromptPart {
    Whole,
    Hold,
    Cap,
    Filling,
    Letter,
    Label,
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
    Gear(usize, Gear),
}

/// The icon of a kind of gear on the belt of a player.
#[derive(Component)]
pub struct GearIcon(usize, Gear);

/// Points at the place the goal of a player names.
#[derive(Component)]
pub struct Marker(usize);

/// Lines of text on screen and how long they stay, the newest last.
#[derive(Default)]
struct Lines(Vec<(String, f32)>);

#[derive(Resource, Default)]
pub struct Messages {
    everybody: Lines,
    only: [Lines; 2],
}

impl Messages {
    fn on(&self, channel: Channel) -> &[(String, f32)] {
        match channel {
            Channel::Everybody => &self.everybody.0,
            Channel::Only(who) => &self.only[who].0,
        }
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
        "M" => Some(KeyCode::KeyM),
        "C" => Some(KeyCode::KeyC),
        "2" => Some(KeyCode::Digit2),
        "3" => Some(KeyCode::Digit3),
        _ => None,
    }
}

fn cap(parent: &mut ChildSpawnerCommands, font: &Font, name: &'static str) {
    parent
        .spawn((
            Cap::new(key_of(name)),
            Plate::Cap(CapState::Ready).node(),
            cap_node(),
        ))
        .with_child(ink(font, name, INK));
}

/// A cap that always has the right letter for the player.
fn cap_for(parent: &mut ChildSpawnerCommands, font: &Font, shows: Shows) {
    parent
        .spawn((
            shows,
            Cap::new(None),
            Plate::Cap(CapState::Ready).node(),
            cap_node(),
        ))
        .with_child(ink(font, "", INK));
}

pub fn spawn_hud(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    let font = &*font;
    let dials = [(); 2].map(|_| images.add(blank_dial()));
    let strip = images.add(blank_strip());
    let marker = images.add(marker());
    let goods = Goods::draw(&mut images);

    commands
        .spawn((Panel::Playing, full_screen()))
        .with_children(|hud| {
            for who in 0..2 {
                hud.spawn((
                    Marker(who),
                    ImageNode::new(marker.clone()),
                    Visibility::Hidden,
                    placed(Node {
                        left: percent(50),
                        top: percent(50),
                        width: px(MARKER_SIZE.x),
                        height: px(MARKER_SIZE.y),
                        ..default()
                    }),
                ));
            }
            spawn_top(
                hud,
                font,
                [Loot::Coal, Loot::Scrap].map(|loot| goods.icon(loot, &art)),
                strip,
            );
            hud.spawn((Panel::Alone, full_screen()))
                .with_children(|alone| {
                    spawn_messages(alone, font);
                    spawn_bottom(alone, font, &art, &dials[0]);
                });
            hud.spawn((Panel::Together, full_screen()))
                .with_children(|together| {
                    spawn_shared_messages(together, font);
                    for (who, dial) in dials.iter().enumerate() {
                        spawn_corner(together, font, &art, dial, who);
                    }
                });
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
                choice_for(
                    page,
                    font,
                    Some(0),
                    Shown::Press(Button::Use),
                    "Back to the title",
                    ACCENT,
                );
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

/// The same, for a key that depends on the player.
fn choice_for(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    who: Option<usize>,
    what: Shown,
    label: &str,
    color: Color,
) {
    let shows = Shows {
        who,
        what,
        is_clickable: true,
    };
    legend_for(parent, font, shows, label, color);
}

fn legend_for(
    parent: &mut ChildSpawnerCommands,
    font: &Font,
    shows: Shows,
    label: &str,
    color: Color,
) {
    parent
        .spawn((Presses(None), legend_node()))
        .with_children(|choice| {
            cap_for(choice, font, shows);
            choice.spawn(lettering(font, label, 1.0, color));
        });
}

fn legend_node() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(3),
        ..default()
    }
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
        .spawn((Presses(presses), legend_node()))
        .with_children(|choice| {
            cap(choice, font, key);
            choice.spawn(lettering(font, label, 1.0, color));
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
            for choices in [
                [
                    ("E", "Begin alone", ACCENT),
                    ("C", "Begin, two of you", ACCENT),
                ],
                [
                    ("2", "Alone, two trips in", DIM),
                    ("3", "Together, two trips in", DIM),
                ],
            ] {
                title
                    .spawn(Node {
                        column_gap: px(12),
                        ..default()
                    })
                    .with_children(|row| {
                        for (key, label, color) in choices {
                            choice(row, font, key, label, color);
                        }
                    });
            }
            title
                .spawn(Node {
                    margin: UiRect::top(px(4)),
                    ..default()
                })
                .with_children(|parent| pages::spawn_controls(parent, font, 0));
            title.spawn(lettering(
                font,
                "Two share the keyboard, WASD and arrows, or take gamepads.",
                1.0,
                DIM,
            ));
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
    hud.spawn(placed(Node {
        top: px(4),
        left: px(4),
        right: px(4),
        column_gap: px(4),
        ..default()
    }))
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
    hud.spawn(placed(Node {
        bottom: px(MESSAGES_FROM_BOTTOM),
        ..message_column()
    }))
    .with_children(|column| spawn_lines(column, font, Channel::Everybody, px(260)));
}

/// Two players read their own lines in their corners, so what both should hear is at the top.
fn spawn_shared_messages(hud: &mut ChildSpawnerCommands, font: &Font) {
    hud.spawn((
        Movable::SharedLines,
        placed(Node {
            top: px(SHARED_MESSAGES_FROM_TOP),
            ..message_column()
        }),
    ))
    .with_children(|column| spawn_lines(column, font, Channel::Everybody, px(240)));
}

fn message_column() -> Node {
    Node {
        left: px(4),
        right: px(4),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(2),
        ..default()
    }
}

fn spawn_lines(column: &mut ChildSpawnerCommands, font: &Font, channel: Channel, width: Val) {
    for line in 0..MESSAGE_LINES {
        column
            .spawn((
                Panel::Message(channel, line),
                Movable::Line(width),
                Plate::Note.node(),
                Node {
                    max_width: width,
                    padding: UiRect::axes(px(7), px(2)),
                    ..default()
                },
            ))
            .with_child((
                Readout::Message(channel, line),
                lettering(font, "", 1.0, TEXT),
                TextLayout::justify(Justify::Center),
            ));
    }
}

fn spawn_bottom(hud: &mut ChildSpawnerCommands, font: &Font, art: &Art, dial: &Handle<Image>) {
    const BELT_WIDTH: f32 = 72.0;
    hud.spawn(placed(Node {
        bottom: px(4),
        left: px(4),
        right: px(4),
        align_items: AlignItems::FlexEnd,
        column_gap: px(4),
        ..default()
    }))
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
                spawn_dial(left, dial, 0);
                spawn_outside(left, 6.0)
                    .insert(Panel::Outside(0))
                    .with_children(|column| {
                        spawn_bag(column, font, 0, 16.0, BAG_SLOTS);
                        column.spawn((Readout::Load, lettering(font, "", 1.0, DIM)));
                    });
            });
        bottom
            .spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                justify_content: JustifyContent::Center,
                ..prompt_row()
            })
            .with_children(|row| {
                for slot in 0..PROMPT_SLOTS {
                    spawn_prompt(row, font, 0, slot);
                }
            });
        spawn_belt(bottom, font, art, 0, BELT_WIDTH);
    });
}

/// Everything one of two players needs to know about themselves. The second corner is a mirror
/// image of the first.
fn spawn_corner(
    hud: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    dial: &Handle<Image>,
    who: usize,
) {
    // `make_room` finds the side.
    hud.spawn((
        Movable::Corner(who),
        placed(Node {
            bottom: px(4),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        }),
    ))
    .with_children(|corner| {
        spawn_lines(corner, font, Channel::Only(who), CORNER_WIDTH);
        corner
            .spawn((Movable::Row(who), prompt_row()))
            .with_children(|row| {
                row.spawn((
                    lettering(font, NAMES[who], 1.0, COATS[who]),
                    Node {
                        margin: UiRect::horizontal(px(3)),
                        ..default()
                    },
                ));
                for slot in 0..PROMPT_SLOTS {
                    spawn_prompt(row, font, who, slot);
                }
            });
        corner
            .spawn((
                Movable::Row(who),
                Node {
                    // In a narrow window the bag goes on top.
                    flex_wrap: FlexWrap::WrapReverse,
                    align_items: AlignItems::FlexStart,
                    column_gap: px(2),
                    row_gap: px(2),
                    ..default()
                },
            ))
            .with_children(|row| {
                spawn_belt(row, font, art, who, 66.0);
                spawn_dial(row, dial, who);
                spawn_outside(row, 4.0)
                    .insert(Panel::Outside(who))
                    .with_children(|column| spawn_bag(column, font, who, 13.0, SLOTS_IN_A_CORNER));
            });
    });
}

/// The first player is at home on the left. While one of them reads, the other one's corner goes to
/// the side without the page, and takes the place of the reader's own if it has to.
pub fn make_room(menu: Res<Menu>, page: Res<PageSide>, mut movables: Query<(&Movable, &mut Node)>) {
    let is_left = |who: usize| match page.0 {
        Some(page_is_left) if !menu.holds(who) => !page_is_left,
        _ => who == 0,
    };
    let edge = |is_here: bool| if is_here { px(4) } else { auto() };
    let width = |usual: Val| match page.0 {
        Some(_) => BESIDE_A_PAGE,
        None => usual,
    };
    for (movable, mut node) in &mut movables {
        let mut wanted = Node::clone(&node);
        match *movable {
            Movable::Corner(who) => {
                let is_taken = page.0.is_some() && menu.holds(who) && is_left(0) == is_left(1);
                wanted.left = edge(is_left(who));
                wanted.right = edge(!is_left(who));
                wanted.max_width = width(CORNER_WIDTH);
                wanted.align_items = match is_left(who) {
                    true => AlignItems::FlexStart,
                    false => AlignItems::FlexEnd,
                };
                wanted.display = match is_taken {
                    true => Display::None,
                    false => Display::Flex,
                };
            }
            Movable::Row(who) => {
                wanted.flex_direction = match is_left(who) {
                    true => FlexDirection::Row,
                    false => FlexDirection::RowReverse,
                }
            }
            Movable::Line(usual) => wanted.max_width = width(usual),
            Movable::SharedLines => {
                let page_or_edge = |is_page: bool| if is_page { BEHIND_A_PAGE } else { px(4) };
                wanted.left = page_or_edge(page.0 == Some(true));
                wanted.right = page_or_edge(page.0 == Some(false));
            }
        }
        if *node != wanted {
            *node = wanted;
        }
    }
}

fn prompt_row() -> Node {
    Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: px(3),
        row_gap: px(2),
        ..default()
    }
}

fn spawn_dial(parent: &mut ChildSpawnerCommands, dial: &Handle<Image>, who: usize) {
    parent
        .spawn((WarmthPanel(who), Node::default()))
        .with_child((
            Dial(who),
            ImageNode::new(dial.clone()),
            Node {
                width: px(DIAL_SIZE),
                height: px(DIAL_SIZE),
                ..default()
            },
        ));
}

fn spawn_outside<'a>(parent: &'a mut ChildSpawnerCommands, padding: f32) -> EntityCommands<'a> {
    parent.spawn((
        Plate::Steel.node(),
        Node {
            padding: UiRect::axes(px(padding), px(1)),
            flex_direction: FlexDirection::Column,
            row_gap: px(1),
            ..default()
        },
    ))
}

fn spawn_belt(parent: &mut ChildSpawnerCommands, font: &Font, art: &Art, who: usize, width: f32) {
    parent
        .spawn((
            Plate::Steel.node(),
            Node {
                width: px(width),
                flex_shrink: 0.0,
                padding: UiRect::axes(px((width - 60.0) / 2.0), px(3)),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
        ))
        .with_children(|belt| {
            for gear in Gear::ALL {
                spawn_gear(belt, font, art, who, gear);
            }
        });
}

fn spawn_bag(
    column: &mut ChildSpawnerCommands,
    font: &Font,
    who: usize,
    side: f32,
    in_a_row: usize,
) {
    column.spawn((Readout::Air(who), lettering(font, "", 1.0, TEXT)));
    column
        .spawn(Node {
            max_width: px((side + 1.0) * in_a_row as f32),
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(1),
            row_gap: px(1),
            ..default()
        })
        .with_children(|row| {
            for slot in 0..BAG_SLOTS {
                row.spawn((
                    BagSlot { who, slot },
                    Plate::Socket.node(),
                    Node {
                        width: px(side),
                        height: px(side),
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
}

fn spawn_gear(belt: &mut ChildSpawnerCommands, font: &Font, art: &Art, who: usize, gear: Gear) {
    belt.spawn((
        Presses(None),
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
                    GearIcon(who, gear),
                    ImageNode::new(art.image(gear.look())),
                    Node {
                        max_height: px(15),
                        max_width: px(15),
                        ..default()
                    },
                ));
                socket.spawn((
                    Tally::new(Stock::Gear(who, gear), None),
                    lettering(font, "", 1.0, TEXT),
                    placed(Node {
                        right: px(1),
                        bottom: px(-3),
                        ..default()
                    }),
                ));
            });
        cap_for(
            column,
            font,
            Shows {
                who: Some(who),
                what: Shown::Press(Button::Gear(gear)),
                is_clickable: true,
            },
        );
    });
}

fn spawn_prompt(row: &mut ChildSpawnerCommands, font: &Font, who: usize, slot: usize) {
    let part = |part| Prompted { who, slot, part };
    row.spawn((
        part(PromptPart::Whole),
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
        prompt.spawn((part(PromptPart::Hold), lettering(font, "hold", 1.0, DIM)));
        prompt
            .spawn((
                part(PromptPart::Cap),
                Cap::new(None),
                Plate::Cap(CapState::Ready).node(),
                cap_node(),
            ))
            .with_children(|cap| {
                cap.spawn((
                    part(PromptPart::Filling),
                    placed(Node {
                        left: px(1),
                        top: px(1),
                        bottom: px(3),
                        width: px(0),
                        ..default()
                    }),
                    BackgroundColor(Color::srgb(0.94, 0.55, 0.16)),
                ));
                cap.spawn((part(PromptPart::Letter), ink(font, "", INK)));
            });
        prompt.spawn((part(PromptPart::Label), lettering(font, "", 1.0, TEXT)));
    });
}

pub fn show_panels(
    screen: Res<State<Screen>>,
    messages: Res<Messages>,
    run: Res<Run>,
    menu: Res<Menu>,
    players: Query<&Player>,
    mut panels: Query<(&Panel, &mut Node)>,
) {
    let screen = *screen.get();
    let is_outside = |who: usize| {
        players
            .iter()
            .any(|player| player.who == who && !player.aboard)
    };
    let everybody_reads = (0..run.crew.len()).all(|who| menu.holds(who));
    for (panel, mut node) in &mut panels {
        let visible = match *panel {
            Panel::Playing => screen == Screen::Playing,
            Panel::Alone => !run.is_together(),
            Panel::Together => run.is_together(),
            Panel::Course => !matches!(run.journey, Journey::Rolling),
            Panel::Strip => matches!(run.journey, Journey::Leg { .. }),
            Panel::Message(channel, line) => {
                let is_covered = match channel {
                    Channel::Everybody => everybody_reads,
                    Channel::Only(who) => menu.holds(who),
                };
                line < messages.on(channel).len() && !is_covered
            }
            Panel::Goal => !everybody_reads && shared_goal(&run, &players) != Goal::default(),
            Panel::Outside(who) => is_outside(who),
            Panel::Title => screen == Screen::Title,
            Panel::Over => screen == Screen::Over,
        };
        show(&mut node, visible);
    }
}

/// There is one ticket. Whoever is out in the snow needs it, most of all with a full bag.
fn shared_goal(run: &Run, players: &Query<&Player>) -> Goal {
    let reader = players
        .iter()
        .filter(|player| !player.aboard && player.is_up())
        .max_by_key(|player| run.crew[player.who].bag.len());
    let (who, aboard) = reader.map_or((0, true), |player| (player.who, false));
    goal(run, who, aboard)
}

/// A new line pushes the one before it up and cuts its time short, but does not swallow it.
pub fn hear(
    time: Res<Time>,
    run: Res<Run>,
    mut said: MessageReader<Say>,
    mut messages: ResMut<Messages>,
) {
    let Messages { everybody, only } = &mut *messages;
    for Lines(lines) in only.iter_mut().chain([&mut *everybody]) {
        for (_, left) in lines.iter_mut() {
            *left -= time.delta_secs();
        }
        lines.retain(|(_, left)| *left > 0.0);
    }
    for Say { line, to } in said.read() {
        let Lines(lines) = match to {
            Some(who) if run.is_together() => &mut only[*who],
            _ => &mut *everybody,
        };
        lines.retain(|(other, _)| other != line);
        for (_, left) in lines.iter_mut() {
            *left = left.min(2.5);
        }
        lines.push((line.clone(), 1.8 + line.len() as f32 * 0.05));
        let old = lines.len().saturating_sub(MESSAGE_LINES);
        lines.drain(..old);
    }
}

pub fn write_readouts(
    run: Res<Run>,
    messages: Res<Messages>,
    players: Query<&Player>,
    exposures: Query<(&Player, &Exposure)>,
    mut readouts: Query<(&Readout, &mut Text, &mut TextColor)>,
) {
    for (readout, mut text, mut color) in &mut readouts {
        let line = match *readout {
            Readout::Clock => format!("{} {}", clock(run.hour), part_of_day(run.hour)),
            Readout::Goal => shared_goal(&run, &players).line,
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
            Readout::Air(who) => exposures
                .iter()
                .find(|(player, _)| player.who == who)
                .map_or(String::new(), |(player, exposure)| {
                    match player.is_up() {
                        true if exposure.huddled => "Together",
                        true => air_word(exposure.air),
                        false => "In the snow",
                    }
                    .into()
                }),
            Readout::Load => {
                let person = &run.crew[0];
                let drag = LOAD_DRAG * person.bag.len() as f32;
                let speed = person.walking_speed();
                color.set_if_neq(TextColor(if speed < HUNTING_SPEED { REFUSED } else { DIM }));
                match (100.0 * drag / (speed + drag)).round() {
                    0.0 => "Bag is empty".into(),
                    share => format!("Load: {share}% slower"),
                }
            }
            Readout::Message(channel, line) => {
                let lines = messages.on(channel);
                let is_newest = line + 1 == lines.len();
                color.set_if_neq(TextColor(if is_newest { TEXT } else { DIM }));
                match lines.get(line) {
                    Some((line, _)) => line.clone(),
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
    let story = match (ending, run.is_together()) {
        (Ending::OutOfCoal, false) => {
            "The stove goes out.\nThe train rolls on for a while, because trains do."
        }
        (Ending::OutOfCoal, true) => {
            "The stove goes out.\nYou sit down back to back. It helps, for a while."
        }
        (Ending::Taken, false) => {
            "The train keeps its schedule.\nSomebody feeds the stove. It is not you."
        }
        (Ending::Taken, true) => {
            "The train keeps its schedule.\nTwo people feed the stove. Neither of them is you."
        }
        (Ending::CrossedAlone, false) => {
            "You cross the Gap.\nYou count what is yours, twice. It is all there, and nothing else is."
        }
        (Ending::CrossedAlone, true) => {
            "You cross the Gap.\nYou count each other, twice. Two. You laugh about it, and count again."
        }
        (Ending::CrossedTogether, false) => {
            "You cross the Gap.\nWhen you step down into the snow, two sets of footprints leave the train."
        }
        (Ending::CrossedTogether, true) => {
            "You cross the Gap.\nWhen you step down into the snow, three sets of footprints leave the train."
        }
    };
    let mut tallies = String::new();
    if run.is_together() {
        for (name, person) in NAMES.iter().zip(&run.crew) {
            let tally = person.tally;
            tallies += &format!(
                "\n{name} carried {}, fell {}, pulled {} up {}",
                tally.carried,
                times(tally.fell),
                NAMES.iter().find(|other| *other != name).unwrap_or(name),
                times(tally.helped),
            );
        }
    }
    let trips = run.trips;
    format!("{story}\n\n{trips} trips{tallies}")
}

fn times(count: u32) -> String {
    match count {
        0 => "never".into(),
        1 => "once".into(),
        2 => "twice".into(),
        _ => format!("{count} times"),
    }
}

/// Puts the right letters on the keys, whatever the players hold in their hands.
pub fn name_caps(
    menu: Res<Menu>,
    players: Query<(&Player, &Controls)>,
    mut caps: Query<(&Shows, &mut Cap, &Children, &ChildOf)>,
    mut letters: Query<&mut Text>,
    mut presses: Query<&mut Presses>,
) {
    for (shows, mut cap, children, parent) in &mut caps {
        let who = shows.who.unwrap_or(menu.who);
        let controls = players
            .iter()
            .find(|(player, _)| player.who == who)
            .map(|(_, controls)| controls.clone())
            .unwrap_or_default();
        let device = controls.device;
        let (name, key, is_down) = match shows.what {
            Shown::Walk => (device.walk_name(), None, false),
            Shown::Press(button) => (
                device.name(button),
                device.key(button),
                controls.press(button).held,
            ),
            Shown::Back if device == Device::Pad => (device.name(Button::Drop), None, false),
            Shown::Back => ("ESC", Some(KeyCode::Escape), false),
        };
        cap.set_if_neq(Cap {
            key,
            is_down: is_down && device == Device::Pad,
            is_held: false,
            is_refused: false,
        });
        if let Some(mut text) = children
            .first()
            .and_then(|&child| letters.get_mut(child).ok())
        {
            put(&mut text, name.into());
        }
        if shows.is_clickable
            && let Ok(mut presses) = presses.get_mut(parent.0)
        {
            presses.set_if_neq(Presses(key));
        }
    }
}

pub fn offer_prompts(
    run: Res<Run>,
    menu: Res<Menu>,
    blackout: Res<Blackout>,
    players: Query<(&Player, &Pos, &Controls, &Target)>,
    mut parts: Query<(
        &Prompted,
        &mut Node,
        Option<&mut Text>,
        Option<&mut TextColor>,
        Option<&mut Cap>,
        Option<&mut Presses>,
    )>,
) {
    let crew: Vec<Mate> = players
        .iter()
        .map(|(player, pos, ..)| Mate::of(player, pos))
        .collect();
    let mut offers = [const { Vec::new() }; 2];
    let mut held = [None; 2];
    let mut hands = [const { None }; 2];
    for (player, _, controls, target) in &players {
        let who = player.who;
        if !menu.holds(who) && !blackout.is_running() {
            offers[who] = prompts(target, &run, player, other_than(&crew, who), controls);
        }
        held[who] = target
            .held_by
            .map(|button| (button, target.held.clamp(0.0, 1.0)));
        hands[who] = Some(controls);
    }
    for (part, mut node, text, color, cap, presses) in &mut parts {
        let prompt = offers[part.who].get(part.slot);
        let controls = hands[part.who];
        let key = prompt.and_then(|prompt| controls?.device.key(prompt.button));
        if let PromptPart::Whole = part.part {
            show(&mut node, prompt.is_some());
            if let Some(mut presses) = presses {
                presses.set_if_neq(Presses(key));
            }
        }
        let (Some(prompt), Some(controls)) = (prompt, controls) else {
            continue;
        };
        match part.part {
            PromptPart::Whole => {}
            PromptPart::Hold => show(&mut node, prompt.is_held),
            PromptPart::Cap => {
                if let Some(mut cap) = cap {
                    cap.set_if_neq(Cap {
                        key,
                        is_down: key.is_none() && controls.press(prompt.button).held,
                        is_held: prompt.is_held,
                        is_refused: prompt.is_refused,
                    });
                }
            }
            PromptPart::Filling => {
                let share = match held[part.who] {
                    Some((button, share)) if button == prompt.button => share,
                    _ => 0.0,
                };
                let width = percent(share * 85.0);
                if node.width != width {
                    node.width = width;
                }
            }
            PromptPart::Letter => {
                if let Some(mut text) = text {
                    put(&mut text, controls.name(prompt.button).into());
                }
            }
            PromptPart::Label => {
                if let (Some(mut text), Some(mut color)) = (text, color) {
                    put(&mut text, prompt.label.clone());
                    color.set_if_neq(TextColor(if prompt.is_refused { DIM } else { TEXT }));
                }
            }
        }
    }
}

impl Cap {
    fn new(key: Option<KeyCode>) -> Self {
        Self {
            key,
            is_down: false,
            is_held: false,
            is_refused: false,
        }
    }

    fn state(&self, keys: &ButtonInput<KeyCode>, is_hovered: bool) -> CapState {
        let is_down = self.is_down
            || self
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
    let count = |who: usize, gear: Gear| run.crew.get(who).map_or(0, |person| person.count(gear));
    for (mut tally, mut text, mut color) in &mut tallies {
        let now = match tally.of {
            Stock::Coal => run.coal,
            Stock::Scrap => run.scrap,
            Stock::Gear(who, gear) => count(who, gear),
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
    for (GearIcon(who, gear), mut icon) in &mut icons {
        let tint = if count(*who, *gear) > 0 {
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
        let Some(person) = run.crew.get(slot.who) else {
            continue;
        };
        show(&mut node, slot.slot < person.bag_size());
        let Some((mut icon, mut visibility)) = children
            .first()
            .and_then(|&child| icons.get_mut(child).ok())
        else {
            continue;
        };
        let loot = person.bag.get(slot.slot);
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

/// Keeps a marker over the place each player's goal names, or at the edge of what they see on the way
/// there.
pub fn point_out(
    time: Res<Time<Real>>,
    run: Res<Run>,
    menu: Res<Menu>,
    views: Res<Views>,
    ui_scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    cameras: Query<(&WorldCamera, &Transform)>,
    players: Query<(&Player, &Pos)>,
    places: Query<(&Action, &Pos)>,
    mut markers: Query<(&Marker, &mut UiTransform, &mut Visibility, &mut ImageNode)>,
) {
    let canvas_pixel = zoom(window.physical_size()) / window.scale_factor();
    let half = window.size() / ui_scale.0 / 2.0;
    let place_of = |who: usize| {
        let (player, from) = players.iter().find(|(player, _)| player.who == who)?;
        let place = goal(&run, who, player.aboard).place?;
        let (_, at) = places.iter().find(|(action, _)| **action == place)?;
        let is_far = at.tile.distance(from.tile) > REACH;
        (!menu.holds(who) && player.is_up() && is_far).then_some((place, at))
    };
    let mut taken: Option<Vec2> = None;
    for (Marker(who), mut transform, mut visibility, mut icon) in &mut markers {
        let view = if views.split { *who } else { 0 };
        let camera = cameras.iter().find(|(camera, _)| camera.0 == view);
        let place = place_of(*who).zip(camera);
        visibility.set_if_neq(if place.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let Some(((action, at), (_, camera))) = place else {
            continue;
        };
        let above = match action {
            Action::RouteTable => 28.0,
            Action::Board => 48.0,
            Action::StepOut => 14.0,
            _ => 42.0,
        };
        let offset = project(at.tile, at.height + above) - camera.translation.truncate();
        let wanted = Vec2::new(offset.x, -offset.y) * canvas_pixel / ui_scale.0;
        let from_bottom = if run.is_together() {
            MESSAGES_FROM_BOTTOM + 16.0
        } else {
            MESSAGES_FROM_BOTTOM
        };
        let (min, max) = (
            Vec2::new(12.0, 38.0) - half,
            half - Vec2::new(12.0, from_bottom),
        );
        let mut shown = wanted.clamp(min, max);
        if views.split {
            let toward_other = views.toward_second * if *who == 0 { 1.0 } else { -1.0 };
            let toward_other = Vec2::new(toward_other.x, -toward_other.y);
            let too_far = shown.dot(toward_other) + MARKER_FROM_LINE;
            shown = (shown - toward_other * too_far.max(0.0)).clamp(min, max);
        }
        let beyond = wanted - shown;
        let quarter_turns = match beyond {
            Vec2 { x: 0.0, y: 0.0.. } => 0.0,
            Vec2 { x, y } if x.abs() > y.abs() => -x.signum(),
            Vec2 { y: 0.0.., .. } => 0.0,
            _ => 2.0,
        };
        // Two people on the way to the same door.
        if taken.is_some_and(|taken| taken.distance(shown) < MARKER_SIZE.x as f32) {
            shown.x += MARKER_SIZE.x as f32 + 1.0;
        }
        taken = Some(shown);
        let tint = if run.is_together() {
            COATS[*who]
        } else {
            Color::WHITE
        };
        if icon.color != tint {
            icon.color = tint;
        }
        let rotation = Rot2::radians(quarter_turns * std::f32::consts::FRAC_PI_2);
        let pulse = ((time.elapsed_secs() * 5.0).sin() * 1.5).round();
        let place = (shown - MARKER_SIZE.as_vec2() / 2.0).round() + Vec2::new(0.0, pulse);
        let translation = Val2::px(place.x, place.y);
        if transform.translation != translation || transform.rotation != rotation {
            transform.translation = translation;
            transform.rotation = rotation;
        }
    }
}
