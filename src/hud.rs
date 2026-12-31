//! What lies over the picture: instruments, prompts, lines of text and pages.

pub mod boss;
pub mod cards;
pub mod chart;
pub mod course;
pub mod craft;
pub mod dash;
pub mod down;
pub mod enamel;
pub mod friend;
pub mod hearth;
pub mod hits;
pub mod itinerary;
mod landscape;
mod legacy;
pub mod lists;
pub mod moment;
pub mod pack;
pub mod pages;
pub mod plant;
pub mod pointer;
pub mod portrait;
pub mod prize;
pub mod return_trip;
pub mod routes;
pub mod toil;
pub mod warmth;

use std::collections::VecDeque;

use bevy::{
    ecs::system::SystemParam,
    math::FloatOrd,
    prelude::*,
    text::{FontSmoothing, LineHeight},
    window::PrimaryWindow,
};

use crate::{
    art::{Art, icons},
    controls::Physical,
    country::degrees,
    effects::{Banner, Gain, Say},
    eyes::{EyeCamera, Eyes, Gaze, in_space, in_the_picture},
    feed::Mouth,
    fire::{ABOUT_TO_BURST, TOO_HOT},
    furnish::{Placing, What},
    goal::{marked, missing},
    haunt::Haunt,
    interact::{Action, placing_prompts, prompts},
    intro::Opening,
    iso::{Pos, project, visible_if},
    journey::{Motion, arrives_in},
    menu::{Menu, MenuKind},
    own::Own,
    rival::Phase,
    route_table::ShownTable,
    run::{Ending, Journey, Run, SLOTS, Screen, Toll},
    settings::{KEYS, Keyed, key},
    spots::ice_danger,
    stops::Stop,
    view::{WorldCamera, zoom},
};
use course::{Chase, Strip, blank_chase, blank_strip};
use enamel::{CapState, MARKER_SIZE, MOUSE_SIZE, Plate, SIGHT_SIZE, marker, sight};
use hearth::{Hearth, blank_hearth, is_short};
use moment::Moment;
use pages::{Pick, Sheet};
use pointer::Presses;
use warmth::{DIAL_SIZE, Dial, blank_dial};

const TEXT: Color = Color::srgb(0.93, 0.90, 0.82);
const DIM: Color = Color::srgb(0.62, 0.66, 0.70);
const ACCENT: Color = Color::srgb(1.0, 0.80, 0.42);
const REFUSED: Color = Color::srgb(1.0, 0.42, 0.34);
const PLAN: Color = Color::srgb(0.55, 0.86, 1.0);
const FIRE: Color = Color::srgb(0.94, 0.45, 0.14);
const EMBERS: Color = Color::srgb(0.95, 0.66, 0.22);
const INK: Color = Color::srgb(0.09, 0.09, 0.11);
/// Under each letter.
const SHADOW: Color = Color::srgba(0.02, 0.02, 0.05, 0.9);
/// Behind words that stand on the picture itself.
const SHADE: Color = Color::srgba(0.02, 0.05, 0.09, 0.7);
/// The letters are drawn on a grid of this many cells for each size of the font. They only stay even
/// if a cell covers whole pixels of the screen.
const CELLS_PER_SIZE: f32 = 1400.0 / 75.0;
const CELLS_PER_LINE: f32 = 20.0;
const CELLS_PER_TIGHT_LINE: f32 = 16.0;
/// A prompt has at most this many keys.
const PROMPT_SLOTS: usize = 3;
/// The pictures of `icons` in the finer pixels.
const ICON: u32 = icons::SIDE as u32;
/// The instruments in the bottom corners.
const BOTTOM_HEIGHT: f32 = 56.0;
/// Seconds for which the level and the stores show after they have changed.
const NEWS_SHOWS: f32 = 6.0;
/// And the names of the gauges, from the first coal on.
const NAMES_SHOW: f32 = 14.0;
/// Seconds in which they come and go.
const COMES_IN: f32 = 0.15;

#[derive(Resource)]
pub struct Font(Handle<bevy::text::Font>);

/// Everything on it is drawn in finer pixels than the pages, because it lies over the picture while
/// one plays.
#[derive(Component)]
pub struct Fine;

/// A picture on it that is so many of the finer pixels high.
#[derive(Component)]
pub struct High(u32);

/// Pixels of the screen for each of the finer ones.
fn fine(zoom: f32) -> f32 {
    (zoom * 2.0 / 3.0).round()
}

/// Knows what lies on something `Fine`.
#[derive(SystemParam)]
pub struct InPlay<'w, 's> {
    parents: Query<'w, 's, &'static ChildOf>,
    fine: Query<'w, 's, (), With<Fine>>,
}

impl InPlay<'_, '_> {
    fn has(&self, node: Entity) -> bool {
        self.parents
            .iter_ancestors(node)
            .any(|it| self.fine.contains(it))
    }
}

/// Comes and goes softly. This is how much of it shows.
#[derive(Component, Default, PartialEq)]
pub struct Softly(f32);

/// Text of this many times the normal height.
#[derive(Component)]
pub struct Letters(f32);

/// Its lines lie as close together as those over the picture.
#[derive(Component)]
pub struct Tight;

/// Text that a system rewrites.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Readout {
    /// What is happening now.
    Now,
    /// Seconds until the fire is out, once they count.
    Fire,
    Boiler,
    Level,
    /// How full the bag is.
    Bag,
    /// Coal, wood and scrap in the train.
    Store(usize),
    Sound,
    Ice,
    Goal,
    /// What to do about it now that all pieces are there.
    Ready,
    /// Wood or scrap for what is laid out.
    Pieces(usize),
    Rounds,
    Flares,
    Slot(usize),
    Speaker(usize),
    Message(usize),
    BannerTitle,
    BannerLine,
    Ending,
    EndingTitle,
    Legacy,
}

#[derive(Component)]
pub enum Panel {
    /// Everything but the title and the last page.
    Playing,
    /// What still warns somebody who looks at the route table.
    AtTheTable,
    /// In the middle, while the mouse turns the head.
    Sight,
    /// What the player reads while in control.
    Instruments,
    Warmth,
    Now,
    Strip,
    Chase,
    Fire,
    /// What the gauge beside it is, for somebody's first round.
    Names,
    Boiler,
    TooHot,
    Level,
    Bag,
    Stores,
    Sound,
    Ice,
    Goal,
    Ready,
    Pieces(usize),
    Weapon,
    Slot(usize),
    Flares,
    Message(usize),
    Speaker(usize),
    Banner,
    /// The name of the stop, out of the way of whatever waits there.
    Place,
    Over,
}

/// The coloured part of a gauge, as wide as what it shows.
#[derive(Component, Clone, Copy)]
pub enum Bar {
    Boiler,
    Embers,
    Sound,
    Ice,
}

/// Jumps when the number in it goes up.
#[derive(Component, Default)]
pub struct Jumps {
    number: u32,
    at: f32,
}

pub fn jump(time: Res<Time<Real>>, mut numbers: Query<(&mut Jumps, Ref<Text>, &mut UiTransform)>) {
    /// Seconds until it is small again.
    const LASTS: f32 = 0.22;
    for (mut jumps, text, mut transform) in &mut numbers {
        if text.is_changed() {
            let digits = |letter: &char| letter.is_ascii_digit();
            let start: String = text.chars().take_while(digits).collect();
            let number = start.parse().unwrap_or(0);
            if number > jumps.number {
                jumps.at = LASTS;
            }
            jumps.number = number;
        }
        if jumps.at > 0.0 {
            jumps.at = (jumps.at - time.delta_secs()).max(0.0);
            transform.scale = Vec2::splat(1.0 + 0.55 * jumps.at / LASTS);
        }
    }
}

/// A small picture that follows what the player has.
#[derive(Component, Clone, Copy)]
pub enum Icon {
    Slot(usize),
    Goal,
}

/// A picture of a key or of the mouse that goes down with the real one.
#[derive(Component, PartialEq)]
pub struct Cap {
    press: Option<Physical>,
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

/// Points at something urgent.
#[derive(Component)]
pub struct Marker;

#[derive(Component)]
pub struct Landing;

/// Hangs over something unfinished and says what it still takes, or why something does not fit.
#[derive(Component)]
pub struct Need;

/// Rises from where something has just been made and says how much.
#[derive(Component)]
pub struct Gained;

/// Lines of text on screen, the newest last.
#[derive(Resource, Default)]
pub struct Message {
    lines: Vec<(Say, f32)>,
    /// What somebody has earned and nobody has read yet.
    earned: VecDeque<Say>,
}

impl Message {
    pub fn clear(&mut self) {
        *self = Self::default();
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
    mut letters: Query<(
        Entity,
        Ref<Letters>,
        Has<Tight>,
        &mut TextFont,
        &mut LineHeight,
    )>,
    mut pictures: Query<(&High, &mut Node)>,
    mut caps: Query<(Entity, &mut Node), (With<Cap>, Without<High>)>,
    in_play: InPlay,
    mut fitted: Local<(UVec2, f32)>,
) {
    let wanted = (window.physical_size(), window.scale_factor());
    if wanted.0.min_element() == 0 {
        return;
    }
    let is_resized = wanted != *fitted;
    *fitted = wanted;
    // The pages need this much room, so in a narrow window they are drawn smaller than the world. But
    // letters cannot be drawn at half their grid.
    const PAGES_NEED: f32 = 384.0;
    let fits = (wanted.0.x as f32 / PAGES_NEED).floor();
    // The world camera can pull back without shrinking the type.
    let zoom = (wanted.0.y as f32 / 240.0).round().min(fits).max(2.0);
    if is_resized {
        ui_scale.0 = zoom / window.scale_factor();
        let pixel = fine(zoom) / zoom;
        for (high, mut node) in &mut pictures {
            node.height = px(high.0 as f32 * pixel);
        }
        for (_, mut node) in caps.iter_mut().filter(|(cap, _)| in_play.has(*cap)) {
            *node = cap_node(pixel);
        }
    }
    for (entity, letters, is_tight, mut font, mut line_height) in &mut letters {
        if !is_resized && !letters.is_added() {
            continue;
        }
        let (cell, line) = match in_play.has(entity) {
            // On a small screen they are as large as on the pages, or nobody could read them.
            true => ((zoom * 2.0 / 5.0).ceil() / zoom, CELLS_PER_TIGHT_LINE),
            false if is_tight => ((zoom / 2.0).round() / zoom, CELLS_PER_TIGHT_LINE),
            false => ((zoom / 2.0).round() / zoom, CELLS_PER_LINE),
        };
        let lines_high = letters.0;
        font.font_size = FontSize::Px(CELLS_PER_SIZE * cell * lines_high);
        *line_height = LineHeight::Px((line * cell * lines_high).ceil());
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
            color: SHADOW,
        },
    )
}

/// Side by side, with so many pixels between them.
fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

/// Beside each other, with so many pixels between them, and as high as the highest of them.
fn apart(gap: f32) -> Node {
    Node {
        column_gap: px(gap),
        ..default()
    }
}

/// With so much room around it, to the sides and above and below.
fn padded(sides: f32, ends: f32) -> Node {
    Node {
        padding: UiRect::axes(px(sides), px(ends)),
        ..default()
    }
}

/// One below the other.
fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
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

/// Covers the screen, with something in the middle of it.
fn backdrop() -> Node {
    Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..full_screen()
    }
}

/// A page in front of everything else. A click beside it closes it.
fn spawn_sheet(
    commands: &mut Commands,
    room: impl Bundle,
    sheet: Node,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((room, GlobalZIndex(1)))
        .with_children(|room| {
            room.spawn((Sheet, Plate::Page.node(), sheet))
                .with_children(fill);
        });
}

/// Lights the row on which the cursor is.
fn light_the_row(picks: &mut Query<(&Pick, &mut Plate)>, cursor: usize) {
    for (pick, mut plate) in picks {
        let lit = pick.0 == cursor;
        plate.set_if_neq(Plate::Row { lit });
    }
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

/// A key or the mouse. A pixel of it is so many of the interface.
fn cap_node(pixel: f32) -> Node {
    Node {
        min_width: px(MOUSE_SIZE.x as f32 * pixel),
        min_height: px(MOUSE_SIZE.y as f32 * pixel),
        padding: UiRect {
            left: px(3.0 * pixel),
            right: px(3.0 * pixel),
            bottom: px(2.0 * pixel),
            ..default()
        },
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// What is pressed where this is written on a cap. Nothing is written on the mouse.
fn press_of(name: &str) -> Option<Physical> {
    let key = match name {
        LEFT => return Some(Physical::Mouse(MouseButton::Left)),
        RIGHT => return Some(Physical::Mouse(MouseButton::Right)),
        "W" => KeyCode::KeyW,
        "A" => KeyCode::KeyA,
        "B" => KeyCode::KeyB,
        "S" => KeyCode::KeyS,
        "D" => KeyCode::KeyD,
        "SPACE" => KeyCode::Space,
        "E" => KeyCode::KeyE,
        "Q" => KeyCode::KeyQ,
        "R" => KeyCode::KeyR,
        "F" => KeyCode::KeyF,
        "H" => KeyCode::KeyH,
        "G" => KeyCode::KeyG,
        "V" => KeyCode::KeyV,
        "C" => KeyCode::KeyC,
        "X" => KeyCode::KeyX,
        "I" => KeyCode::KeyI,
        "J" => KeyCode::KeyJ,
        "K" => KeyCode::KeyK,
        "L" => KeyCode::KeyL,
        "N" => KeyCode::KeyN,
        "O" => KeyCode::KeyO,
        "U" => KeyCode::KeyU,
        "4" => KeyCode::Digit4,
        "M" => KeyCode::KeyM,
        "TAB" => KeyCode::Tab,
        "ESC" => KeyCode::Escape,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        "-" => KeyCode::Minus,
        "+" => KeyCode::Equal,
        _ => return None,
    };
    Some(Physical::Key(key))
}

/// Shown as the small mouse.
const LEFT: &str = "left";
const RIGHT: &str = "right";

fn cap(parent: &mut ChildSpawnerCommands, font: &Font, name: &'static str) {
    let press = press_of(name);
    let mut cap = blank_cap(parent, press);
    match press {
        Some(Physical::Mouse(_)) => {}
        Some(Physical::Key(code)) if KEYS.iter().any(|(it, _)| *it == code) => {
            let keyed = Keyed("", code, "");
            cap.with_child((ink(font, &keyed.line(), INK), keyed));
        }
        _ => {
            cap.with_child(ink(font, name, INK));
        }
    }
}

fn blank_cap<'a>(
    parent: &'a mut ChildSpawnerCommands,
    press: Option<Physical>,
) -> EntityCommands<'a> {
    let cap = Cap {
        press,
        is_held: false,
        is_refused: false,
    };
    parent.spawn((cap.plate(CapState::Ready).node(), cap, cap_node(1.0)))
}

pub fn spawn_hud(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    let font = &*font;
    let dial = images.add(blank_dial());
    let same_dial = dial.clone();
    let hearth = images.add(blank_hearth());
    let strip = images.add(blank_strip());
    let chase = images.add(blank_chase());
    let marker = images.add(marker());
    let landing = images.add(enamel::landing());
    let sight = images.add(sight());
    let [coal, wood, scrap] =
        [icons::Icon::Coal, icons::Icon::Wood, icons::Icon::Scrap].map(|icon| art.icon(icon));
    let pieces = [wood.clone(), scrap.clone()];
    let stores = [coal, wood, scrap];
    let bag = art.icon(icons::Icon::DeepPockets);

    commands
        .spawn((Panel::Playing, Fine, full_screen()))
        .with_children(|hud| {
            let in_the_middle = || Node {
                left: percent(50),
                top: percent(50),
                ..default()
            };
            hud.spawn((
                Landing,
                ImageNode::new(landing),
                Visibility::Hidden,
                placed(Node {
                    width: px(enamel::LANDING_SIZE.x),
                    height: px(enamel::LANDING_SIZE.y),
                    ..in_the_middle()
                }),
            ));
            hud.spawn((
                Marker,
                ImageNode::new(marker),
                Visibility::Hidden,
                placed(Node {
                    width: px(MARKER_SIZE.x),
                    height: px(MARKER_SIZE.y),
                    ..in_the_middle()
                }),
            ));
            hud.spawn((
                Gained,
                lettering(font, "", 1.0, ACCENT),
                Visibility::Hidden,
                placed(in_the_middle()),
            ));
            hud.spawn((
                Need,
                BackgroundColor(SHADE),
                lettering(font, "", 1.0, PLAN),
                Visibility::Hidden,
                placed(Node {
                    padding: UiRect::horizontal(px(4)),
                    ..in_the_middle()
                }),
            ));
            hud.spawn((
                Panel::Sight,
                ImageNode::new(sight),
                placed(Node {
                    width: px(SIGHT_SIZE.x),
                    height: px(SIGHT_SIZE.y),
                    margin: UiRect::all(px(SIGHT_SIZE.x as f32 / -2.0)),
                    ..in_the_middle()
                }),
            ));
            toil::spawn_toil(hud);
            dash::spawn_recovery(hud, &mut images);
            spawn_top(hud, font, pieces, [strip, chase], |left| {
                spawn_fire(left, font, hearth);
                spawn_stores(left, font, stores);
                spawn_sound(left, font);
                spawn_ice(left, font);
                spawn_bag(left, font, bag);
                chart::hint(left, font);
            });
            // High enough to leave what it speaks of in sight.
            spawn_banner(hud, font, Panel::Banner, 14.0, 3.0);
            spawn_banner(hud, font, Panel::Place, 13.0, 2.0);
            prize::spawn_prize(hud, font);
            spawn_bottom(hud, font, dial, art.icon(icons::Icon::Flare));
            chart::spawn(hud, font, &mut images);
        });
    commands
        .spawn((
            Panel::AtTheTable,
            Fine,
            full_screen(),
            // Over the page of the table.
            GlobalZIndex(2),
        ))
        .with_children(|above| {
            above.spawn((
                Panel::Warmth,
                warmth::SameDial,
                High(DIAL_SIZE),
                ImageNode::new(same_dial),
                placed(Node {
                    top: px(4),
                    left: px(4),
                    ..default()
                }),
            ));
            // Above the question whether to go to the plant.
            spawn_banner(above, font, Panel::Banner, 2.0, 2.0);
        });
    itinerary::spawn(&mut commands, &mut images);
    hits::spawn_strokes(&mut commands, &mut images);
    friend::spawn_friend(&mut commands, font, &mut images);
    down::spawn_down(&mut commands, font);
    moment::spawn_moment(&mut commands, font);
    spawn_last_page(&mut commands, font, &mut images);
}

fn spawn_last_page(commands: &mut Commands, font: &Font, images: &mut Assets<Image>) {
    commands
        .spawn((
            Panel::Over,
            backdrop(),
            BackgroundColor(Color::srgba(0.02, 0.02, 0.04, 0.78)),
        ))
        .with_children(|over| {
            return_trip::vista(over, images);
            over.spawn((
                return_trip::Ticket,
                Plate::Page.node(),
                Node {
                    max_width: px(310),
                    padding: UiRect::axes(px(14), px(9)),
                    align_items: AlignItems::Center,
                    ..column(5.0)
                },
            ))
            .with_children(|page| {
                page.spawn((Readout::EndingTitle, lettering(font, "", 2.0, REFUSED)));
                page.spawn((
                    Readout::Ending,
                    lettering(font, "", 1.0, TEXT),
                    TextLayout::justify(Justify::Center),
                ));
                page.spawn((
                    Readout::Legacy,
                    lettering(font, "", 1.0, ACCENT),
                    TextLayout::justify(Justify::Center),
                ));
                page.spawn(apart(14.0)).with_children(|row| {
                    legend(row, font, LEFT, "Again", ACCENT, Some(KeyCode::Enter));
                    choice(row, font, "ESC", "Title", DIM);
                });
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
    let key_code = match press_of(key) {
        Some(Physical::Key(code)) => Some(code),
        _ => None,
    };
    legend(parent, font, key, label, color, key_code);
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
        .spawn((Presses(presses), row(3.0)))
        .with_children(|choice| {
            cap(choice, font, key);
            choice.spawn(lettering(font, label, 1.0, color));
        });
}

fn spawn_banner(
    hud: &mut ChildSpawnerCommands,
    font: &Font,
    panel: Panel,
    top: f32,
    lines_high: f32,
) {
    hud.spawn((
        panel,
        placed(Node {
            top: percent(top),
            left: px(0),
            right: px(0),
            align_items: AlignItems::Center,
            ..column(0.0)
        }),
    ))
    .with_children(|banner| {
        banner.spawn((
            Readout::BannerTitle,
            lettering(font, "", lines_high, ACCENT),
        ));
        banner.spawn((
            Readout::BannerLine,
            BackgroundColor(SHADE),
            lettering(font, "", 1.0, TEXT),
            padded(4.0, 0.0),
        ));
    });
}

/// A dark groove with something in it that grows to the right.
fn gauge(parent: &mut ChildSpawnerCommands, bar: Bar, marks: &[f32]) {
    parent
        .spawn((
            Plate::Socket.node(),
            Node {
                min_width: px(44),
                height: px(3),
                ..default()
            },
        ))
        .with_children(|groove| {
            groove.spawn((
                bar,
                BackgroundColor(FIRE),
                Node {
                    width: px(0),
                    ..default()
                },
            ));
            for mark in marks {
                groove.spawn((
                    BackgroundColor(Color::srgba(0.95, 0.92, 0.84, 0.75)),
                    placed(Node {
                        left: percent(mark * 100.0),
                        height: percent(100),
                        width: px(1),
                        ..default()
                    }),
                ));
            }
        });
}

/// What the plates in the corners need.
const SIDE_WIDTH: f32 = 84.0;

fn spawn_top(
    hud: &mut ChildSpawnerCommands,
    font: &Font,
    pieces: [Handle<Image>; 2],
    [strip, chase]: [Handle<Image>; 2],
    fill_left: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let side = |align_items| Node {
        flex_basis: px(0),
        flex_grow: 1.0,
        // Where the three do not fit beside each other, the right one goes below.
        min_width: px(SIDE_WIDTH),
        align_items,
        ..column(2.0)
    };
    hud.spawn((
        Panel::Instruments,
        placed(Node {
            top: px(4),
            left: px(4),
            right: px(4),
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(4),
            row_gap: px(3),
            ..default()
        }),
    ))
    .with_children(|top| {
        top.spawn(side(AlignItems::FlexStart))
            .with_children(fill_left);
        top.spawn(Node {
            align_items: AlignItems::Center,
            ..column(1.0)
        })
        .with_children(|column| {
            column
                .spawn((Panel::Now, Plate::Glass.node(), padded(4.0, 0.0)))
                .with_child((Readout::Now, lettering(font, "", 1.0, TEXT)));
            plant::spawn(column, font);
            column.spawn((Panel::Strip, Node::default())).with_child((
                Strip,
                High(course::SIZE.y),
                ImageNode::new(strip),
            ));
            column
                .spawn((Panel::Chase, Plate::Glass.node(), padded(3.0, 1.0)))
                .with_child((Chase, High(course::CHASE.y), ImageNode::new(chase)));
        });
        top.spawn(side(AlignItems::FlexEnd))
            .with_children(|right| spawn_goal(right, font, pieces));
    });
}

fn spawn_fire(left: &mut ChildSpawnerCommands, font: &Font, hearth: Handle<Image>) {
    left.spawn((
        Plate::Glass.node(),
        Node {
            padding: UiRect::axes(px(2), px(1)),
            ..column(1.0)
        },
    ))
    .with_children(|plate| {
        plate.spawn(row(3.0)).with_children(|row| {
            row.spawn((Hearth, High(hearth::SIZE.y), ImageNode::new(hearth)));
            row.spawn((
                Panel::Fire,
                Readout::Fire,
                lettering(font, "", 1.0, REFUSED),
            ));
            row.spawn((
                Panel::Names,
                Softly::default(),
                lettering(font, "The train's fire.\nFeed it coal.", 1.0, ACCENT),
            ));
        });
        plate
            .spawn((Panel::Boiler, column(0.0)))
            .with_children(|boiler| {
                gauge(boiler, Bar::Boiler, &[TOO_HOT, ABOUT_TO_BURST]);
                boiler.spawn((
                    Panel::TooHot,
                    Readout::Boiler,
                    lettering(font, "", 1.0, REFUSED),
                ));
            });
    });
}

fn spawn_goal(right: &mut ChildSpawnerCommands, font: &Font, pieces: [Handle<Image>; 2]) {
    right
        .spawn((
            Panel::Goal,
            Plate::Glass.node(),
            Node {
                max_width: px(136),
                padding: UiRect::axes(px(3), px(1)),
                ..column(0.0)
            },
        ))
        .with_children(|ticket| {
            ticket.spawn(row(3.0)).with_children(|row| {
                row.spawn((Icon::Goal, High(ICON), ImageNode::default()));
                row.spawn((Readout::Goal, lettering(font, "", 1.0, TEXT)));
            });
            ticket.spawn((
                Panel::Ready,
                Readout::Ready,
                lettering(font, "", 1.0, ACCENT),
            ));
            ticket.spawn(apart(8.0)).with_children(|line| {
                for (index, icon) in pieces.into_iter().enumerate() {
                    line.spawn((Panel::Pieces(index), row(3.0)))
                        .with_children(|piece| {
                            piece.spawn((High(ICON), ImageNode::new(icon)));
                            piece.spawn((
                                Readout::Pieces(index),
                                Jumps::default(),
                                lettering(font, "", 1.0, TEXT),
                            ));
                        });
                }
            });
        });
}

fn spawn_message(column: &mut ChildSpawnerCommands, font: &Font, line: usize) {
    column
        .spawn((
            Panel::Message(line),
            Presses(None),
            Plate::Glass.node(),
            Node {
                max_width: px(200),
                padding: UiRect::axes(px(4), px(0)),
                ..row(4.0)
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

fn spawn_bottom(
    hud: &mut ChildSpawnerCommands,
    font: &Font,
    dial: Handle<Image>,
    flare: Handle<Image>,
) {
    let corner = |align_items| Node {
        width: px(SIDE_WIDTH),
        flex_shrink: 0.0,
        align_items: AlignItems::FlexEnd,
        justify_content: align_items,
        column_gap: px(2),
        ..default()
    };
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
            .spawn(corner(JustifyContent::FlexStart))
            .with_children(|left| {
                // It has the corner for itself, but for a moment after something was learnt.
                left.spawn((
                    Panel::Warmth,
                    Dial,
                    High(DIAL_SIZE),
                    ImageNode::new(dial),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                left.spawn((
                    Panel::Names,
                    Softly::default(),
                    Plate::Glass.node(),
                    Node {
                        flex_shrink: 0.0,
                        ..padded(3.0, 0.0)
                    },
                ))
                .with_child((
                    lettering(font, "Your warmth.\nAt zero you die.", 1.0, ACCENT),
                    TextLayout::no_wrap(),
                ));
                left.spawn((
                    Panel::Level,
                    Softly::default(),
                    Plate::Glass.node(),
                    Node {
                        padding: UiRect::new(px(3), px(3), px(0), px(2)),
                        ..column(0.0)
                    },
                ))
                .with_children(|plate| {
                    plate.spawn((Readout::Level, lettering(font, "", 1.0, ACCENT)));
                    gauge(plate, Bar::Embers, &[]);
                });
            });
        bottom
            .spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                align_items: AlignItems::Center,
                ..column(2.0)
            })
            .with_children(|column| {
                for line in 0..MESSAGE_LINES {
                    spawn_message(column, font, line);
                }
                column
                    .spawn(Node {
                        // Room for a prompt, so that the lines above stay where they are.
                        min_height: px(16),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        row_gap: px(2),
                        ..row(3.0)
                    })
                    .with_children(|row| {
                        for slot in 0..PROMPT_SLOTS {
                            spawn_prompt(row, font, slot);
                        }
                    });
                boss::spawn_boss(column, font);
            });
        bottom
            .spawn(corner(JustifyContent::FlexEnd))
            .with_children(|right| {
                right
                    .spawn((
                        Panel::Weapon,
                        Plate::Glass.node(),
                        Node {
                            padding: UiRect::axes(px(3), px(1)),
                            align_items: AlignItems::FlexEnd,
                            ..column(1.0)
                        },
                    ))
                    .with_children(|belt| {
                        spawn_weapon(belt, font);
                        spawn_flares(belt, font, flare);
                    });
            });
    });
}

fn spawn_weapon(belt: &mut ChildSpawnerCommands, font: &Font) {
    belt.spawn((Readout::Rounds, lettering(font, "", 1.0, TEXT)));
    // One above the other, or they would reach the prompt in the middle.
    let slots = Node {
        align_items: AlignItems::FlexEnd,
        ..column(0.0)
    };
    belt.spawn(slots).with_children(|slots| {
        for slot in 0..SLOTS {
            slots
                .spawn((Panel::Slot(slot), row(2.0)))
                .with_children(|place| {
                    place.spawn((
                        Readout::Slot(slot),
                        lettering(font, ["1", "2", "3"][slot], 1.0, DIM),
                    ));
                    place.spawn((Icon::Slot(slot), High(ICON), ImageNode::default()));
                });
        }
    });
}

/// A picture and a number, side by side.
fn count(parent: &mut ChildSpawnerCommands, font: &Font, icon: Handle<Image>, readout: Readout) {
    parent.spawn(row(1.0)).with_children(|line| {
        line.spawn((High(ICON), ImageNode::new(icon)));
        line.spawn((readout, Jumps::default(), lettering(font, "", 1.0, TEXT)));
    });
}

fn quiet_plate() -> impl Bundle {
    (
        Softly::default(),
        Plate::Glass.node(),
        Node {
            padding: UiRect::new(px(1), px(3), px(0), px(0)),
            ..apart(3.0)
        },
    )
}

/// What lies in the train, under the fire that eats it.
fn spawn_stores(left: &mut ChildSpawnerCommands, font: &Font, icons: [Handle<Image>; 3]) {
    left.spawn((Panel::Stores, quiet_plate()))
        .with_children(|plate| {
            for (index, icon) in icons.into_iter().enumerate() {
                count(plate, font, icon, Readout::Store(index));
            }
        });
}

const SOUND_MARKS: [f32; 2] = [0.5, 0.75];

fn sound(run: &Run) -> (f32, &'static str, Color) {
    let share = run.visitors.sound / run.sound_limit();
    if share >= SOUND_MARKS[1] {
        (share, "LOUD", REFUSED)
    } else if share >= SOUND_MARKS[0] {
        (share, "RISING", ACCENT)
    } else {
        (share, "QUIET", DIM)
    }
}

fn spawn_sound(left: &mut ChildSpawnerCommands, font: &Font) {
    left.spawn((
        Panel::Sound,
        Plate::Note.node(),
        Node {
            min_width: px(60),
            padding: UiRect::axes(px(6), px(2)),
            ..column(2.0)
        },
    ))
    .with_children(|plate| {
        plate.spawn((Readout::Sound, lettering(font, "", 1.0, DIM)));
        gauge(plate, Bar::Sound, &SOUND_MARKS);
    });
}

fn spawn_ice(left: &mut ChildSpawnerCommands, font: &Font) {
    left.spawn((
        Panel::Ice,
        Plate::Note.node(),
        Node {
            min_width: px(60),
            padding: UiRect::axes(px(6), px(2)),
            ..column(2.0)
        },
    ))
    .with_children(|plate| {
        plate.spawn((Readout::Ice, lettering(font, "", 1.0, DIM)));
        gauge(plate, Bar::Ice, &[THIN_ICE]);
    });
}

/// From here on the ice gives way with the next thing in the bag, or soon.
const THIN_ICE: f32 = 0.8;

/// How near the ice is to giving way under the player at this computer, in a word and its colour too.
/// It speaks of whatever they would carry onto it, so it can be read before the first step.
fn ice(run: &Run, own: &Own) -> (f32, &'static str, Color) {
    let danger = ice_danger(run.me.bag.len(), own.player.on_ice);
    match danger {
        1.0.. => (danger, "will not hold", REFUSED),
        THIN_ICE.. => (danger, "barely holds", ACCENT),
        _ => (danger, "holds", DIM),
    }
}

/// Outside it takes the place of the stores.
fn spawn_bag(left: &mut ChildSpawnerCommands, font: &Font, icon: Handle<Image>) {
    left.spawn((Panel::Bag, quiet_plate()))
        .with_children(|plate| count(plate, font, icon, Readout::Bag));
}

fn spawn_flares(belt: &mut ChildSpawnerCommands, font: &Font, look: Handle<Image>) {
    belt.spawn((Panel::Flares, row(2.0))).with_children(|line| {
        cap(line, font, "F");
        line.spawn((High(ICON), ImageNode::new(look)));
        line.spawn((
            Readout::Flares,
            Jumps::default(),
            lettering(font, "", 1.0, TEXT),
        ));
    });
}

fn spawn_prompt(line: &mut ChildSpawnerCommands, font: &Font, slot: usize) {
    line.spawn((
        PromptPart::Whole(slot),
        Presses(None),
        Plate::Glass.node(),
        Node {
            padding: UiRect::axes(px(3), px(1)),
            max_width: percent(100),
            ..row(3.0)
        },
    ))
    .with_children(|prompt| {
        prompt.spawn((PromptPart::Hold(slot), lettering(font, "hold", 1.0, DIM)));
        prompt
            .spawn((
                PromptPart::Cap(slot),
                Cap {
                    press: None,
                    is_held: false,
                    is_refused: false,
                },
                Plate::Cap(CapState::Ready).node(),
                cap_node(1.0),
            ))
            .with_child((PromptPart::Letter(slot), ink(font, "", INK)));
        prompt.spawn((PromptPart::Label(slot), lettering(font, "", 1.0, TEXT)));
        prompt.spawn((
            PromptPart::Filling(slot),
            placed(Node {
                left: px(0),
                bottom: px(0),
                height: px(1),
                width: px(0),
                ..default()
            }),
            BackgroundColor(FIRE),
        ));
    });
}

pub fn show_panels(
    screen: Res<State<Screen>>,
    message: Res<Message>,
    run: Res<Run>,
    own: Res<Own>,
    opening: Res<Opening>,
    (menu, route_table, party): (Res<Menu>, Res<ShownTable>, Res<crate::party::Party>),
    (eyes, gaze): (Res<Eyes>, Res<Gaze>),
    (banner, moment, ground): (Res<Banner>, Res<Moment>, Res<crate::ground::Ground>),
    time: Res<Time<Real>>,
    mut panels: Query<(&Panel, &mut Node, Option<&mut Softly>)>,
    cards: Query<(), With<cards::Hand>>,
    (mut learnt, mut stored): (Local<News<[u32; 2]>>, Local<News<[u32; 3]>>),
    mut named_for: Local<f32>,
) {
    let screen = *screen.get();
    let dt = time.delta_secs();
    // What a round begins with is nothing new.
    let is_new_round = screen != Screen::Playing || opening.is_on();
    let is_learnt = learnt.are_fresh([run.me.level, run.me.embers], is_new_round, dt);
    let is_stored = stored.are_fresh([run.coal, run.wood, run.scrap], is_new_round, dt);
    let is_reading = menu.is_open();
    // The title over the cards stands where the sign hangs.
    let is_learning =
        matches!(menu.kind, Some(MenuKind::Learn | MenuKind::Blueprints)) || !cards.is_empty();
    // A tour begins with a live fire but no completed journeys.
    let is_awake = run.tries.touring || run.trips > 0 || run.tally.coal_burnt > 0;
    if is_new_round {
        *named_for = 0.0;
    } else if is_awake && !is_reading {
        *named_for += dt;
    }
    // The table fills the picture, and everything on it has a place of its own.
    let is_at_the_table = route_table.is_on();
    for (panel, mut node, softly) in &mut panels {
        let visible = match panel {
            Panel::Playing => {
                screen == Screen::Playing
                    && !opening.is_on()
                    && !is_at_the_table
                    && (!run.tries.photograph || is_reading || run.ending.is_some())
            }
            Panel::AtTheTable => screen == Screen::Playing && is_at_the_table,
            Panel::Sight => *eyes == Eyes::Own && gaze.away < 1.0 && !is_reading,
            // Before the first coal there is one thing to do, and nothing else on the screen.
            Panel::Instruments => is_awake && !is_reading,
            Panel::Warmth => {
                // The cars behind bite before the first fire does burn.
                (is_awake || run.warmth_share() < 99.0)
                    && !menu.stops_the_world()
                    && !run.tries.flying
            }
            Panel::Now => !matches!(run.journey, Journey::Rolling) && !is_learning,
            Panel::Strip => {
                matches!(run.journey, Journey::Leg { .. })
                    && run.rival.phase.is_none()
                    && !is_learning
            }
            Panel::Chase => run.rival.distance().is_some() && !is_learning,
            Panel::Fire => is_short(&run) || !run.is_burning(),
            Panel::Names => {
                is_awake && !is_reading && *named_for < NAMES_SHOW && party.is_first_round(&run)
            }
            Panel::Boiler => run.fire.pressure > 0.04,
            Panel::TooHot => run.fire.pressure >= TOO_HOT,
            Panel::Level => is_learnt && !is_reading,
            Panel::Bag => !run.me.bag.is_empty() && !is_reading,
            // The page of the pack has them on it.
            Panel::Stores => {
                let matter = is_stored || is_coal_short(&run) || is_about_the_stores(&own);
                own.player.aboard && !is_reading && matter
            }
            Panel::Sound => run.sound_matters() && !is_reading,
            Panel::Ice => {
                run.is_docked()
                    && !ground.ice.is_empty()
                    && !own.player.aboard
                    && run.me.fallen.is_none()
                    && !is_reading
            }
            // Before the first stop nobody has seen wood or scrap.
            Panel::Goal => {
                run.ticket().is_some()
                    && (run.trips > 0 || run.is_docked())
                    && !is_reading
                    && !run.tries.touring
                    && (own.player.aboard || run.journey != Journey::Docked(Stop::Station))
            }
            Panel::Ready => run.ticket().is_some_and(|wish| wish.is_affordable(&run)),
            Panel::Pieces(index) => run
                .ticket()
                .is_some_and(|wish| wish.pieces(&run)[*index].2 > 0),
            // Its keys do something else for somebody who flies.
            Panel::Weapon => {
                is_awake
                    && !is_reading
                    && !run.tries.flying
                    && run.me.slots.iter().any(Option::is_some)
            }
            Panel::Slot(slot) => run.me.slots[*slot].is_some(),
            Panel::Flares => run.me.flares > 0,
            // The world goes on behind most pages, so it can still warn somebody who reads.
            Panel::Message(line) => {
                *line < message.lines.len()
                    && !menu.stops_the_world()
                    && !(run.tries.touring && is_reading)
            }
            Panel::Speaker(line) => message
                .lines
                .get(*line)
                .is_some_and(|(said, _)| said.speaker.is_some()),
            Panel::Banner | Panel::Place => {
                // Whoever has been left behind reads there what that means for them.
                banner.of(own.player.who).is_some_and(|it| {
                    it.gun.is_none()
                        && it.is_place == matches!(panel, Panel::Place)
                        && (!is_reading || it.is_bad && !menu.stops_the_world())
                        && (it.is_bad || !moment.is_on() && !is_at_the_table)
                }) && !run.is_gone(own.player.who)
                    && !is_learning
                    && screen == Screen::Playing
            }
            Panel::Over => screen == Screen::Over && !moment.is_on(),
        };
        let Some(mut softly) = softly else {
            show(&mut node, visible);
            continue;
        };
        let step = if visible { dt } else { -dt } / COMES_IN;
        let share = (softly.0 + step).clamp(0.0, 1.0);
        softly.set_if_neq(Softly(share));
        show(&mut node, share > 0.0);
    }
}

/// Numbers that show only for a while after one of them has changed.
#[derive(Default)]
pub struct News<T> {
    numbers: T,
    left: f32,
}

impl<T: PartialEq> News<T> {
    fn are_fresh(&mut self, numbers: T, is_new_round: bool, dt: f32) -> bool {
        self.left = match self.numbers == numbers {
            _ if is_new_round => 0.0,
            true => (self.left - dt).max(0.0),
            false => NEWS_SHOWS,
        };
        self.numbers = numbers;
        self.left > 0.0
    }
}

/// It would not do for one more ride, which is when the page of routes warns too.
fn is_coal_short(run: &Run) -> bool {
    MenuKind::Routes.is_urgent(run)
}

/// Whether the player looks at something that takes pieces out of the stores or puts some in, or holds
/// up something that will.
fn is_about_the_stores(own: &Own) -> bool {
    let is_a_plan = |placing: Placing| matches!(placing.what, What::Plan(_));
    let does_trade = |action| {
        matches!(
            action,
            Action::Stove
                | Action::Lever
                | Action::Switch(_)
                | Action::Bench
                | Action::Press
                | Action::Plan
                | Action::Stores
        )
    };
    // A radiator and the like have a mouth only while it is their turn.
    own.target.mouth.is_some()
        || own.target.action.is_some_and(does_trade)
        || own.player.placing.is_some_and(is_a_plan)
}

/// Makes what comes or goes as solid as it is meant to be. All of it is opaque but the shadows.
pub fn soften(
    panels: Query<(Entity, &Softly), Changed<Softly>>,
    children: Query<&Children>,
    mut parts: Query<(
        Option<&mut ImageNode>,
        Option<(&mut TextColor, &mut TextShadow)>,
    )>,
    mut bars: Query<&mut BackgroundColor, With<Bar>>,
) {
    for (panel, Softly(share)) in &panels {
        for part in std::iter::once(panel).chain(children.iter_descendants(panel)) {
            let Ok((image, text)) = parts.get_mut(part) else {
                continue;
            };
            if let Some(mut image) = image {
                image.color.set_alpha(*share);
            }
            if let Ok(mut bar) = bars.get_mut(part) {
                bar.0.set_alpha(*share);
            }
            if let Some((mut color, mut shadow)) = text {
                color.0.set_alpha(*share);
                shadow.color.set_alpha(SHADOW.alpha() * share);
            }
        }
    }
}

/// A new line pushes the one before it up and cuts its time short, but does not swallow it. What somebody has
/// earned comes one after the other.
pub fn hear(
    time: Res<Time>,
    opening: Res<Opening>,
    mut said: MessageReader<Say>,
    mut message: ResMut<Message>,
) {
    let is_earned = |say: &Say| matches!(say.speaker, Some("STAMP" | "TROPHY" | "ACHIEVED"));
    let Message { lines, earned } = &mut *message;
    // Nobody can read them before the opening is over.
    for (_, left) in lines.iter_mut().filter(|_| !opening.is_on()) {
        *left -= time.delta_secs();
    }
    lines.retain(|(_, left)| *left > 0.0);
    let (new, others): (Vec<Say>, Vec<Say>) = said.read().cloned().partition(is_earned);
    earned.extend(new);
    let has_room = !lines.iter().any(|(say, _)| is_earned(say));
    let next = has_room.then(|| earned.pop_front()).flatten();
    for say in others.into_iter().chain(next) {
        lines.retain(|(other, _)| *other != say);
        for (_, left) in lines.iter_mut() {
            *left = left.min(2.5);
        }
        let lasts = 2.0 + say.line.len() as f32 * 0.05;
        lines.push((say, lasts));
        let old = lines.len().saturating_sub(MESSAGE_LINES);
        lines.drain(..old);
    }
}

/// What is happening now, in a few words.
fn now(run: &Run, motion: &Motion, here: Vec2) -> String {
    if run.is_lied_to {
        return "TURN AROUND".into();
    }
    if let Some(left) = run.rival.time_left() {
        return format!("THE TRACKS SPLIT IN {:.0} S", left.ceil());
    }
    match run.rival.phase {
        Some(Phase::Parting(_)) => return "THE TRACKS PART".into(),
        Some(_) => return "IT COMES ALONGSIDE".into(),
        None => {}
    }
    match run.journey {
        Journey::Rolling => String::new(),
        Journey::Docked(stop) => {
            let minutes = (run.hour.rem_euclid(24.0) * 60.0) as u32;
            let district = crate::stops::districts::square(stop)
                .filter(|centre| here.distance_squared(*centre) < 121. && run.expedition.discovered)
                .and_then(|_| crate::stops::districts::name(stop));
            let name = district.unwrap_or_else(|| stop.name()).to_uppercase();
            let cold = degrees(stop, run.trips, run.hour);
            format!("{name}   {}:{:02}   {cold}°", minutes / 60, minutes % 60)
        }
        Journey::Leg { .. } if motion.is_in_a_tunnel() => "TUNNEL".into(),
        Journey::Leg { left, .. } if run.drill == crate::pit::Drill::IceAhead => {
            crate::pit::Drill::sign(run, left, motion.speed)
        }
        Journey::Leg { to, .. } => match arrives_in(run) {
            // The strip under it shows how far it still is.
            Some(_) => to.name().to_uppercase(),
            None if run.is_burning() => "GETTING UP STEAM".into(),
            None => "THE TRAIN STANDS".into(),
        },
    }
}

pub fn write_readouts(
    run: Res<Run>,
    party: Res<crate::party::Party>,
    own: Res<Own>,
    motion: Res<Motion>,
    message: Res<Message>,
    banner: Res<Banner>,
    mut readouts: Query<(&Readout, &mut Text, &mut TextColor, &mut Node)>,
) {
    for (readout, mut text, mut color, mut node) in &mut readouts {
        let line = match *readout {
            Readout::Now => now(&run, &motion, own.tile),
            Readout::Fire if run.is_burning() => format!("{:.0} s", run.fire_lasts().ceil()),
            Readout::Fire => "out".into(),
            Readout::Boiler => match run.fire.pressure {
                ABOUT_TO_BURST.. => "It will burst",
                _ => "Too hot",
            }
            .into(),
            Readout::Bag => {
                let (carried, room) = (run.me.bag.len(), run.bag_size());
                let is_heavy = run.is_slowed_by_the_bag();
                color.set_if_neq(TextColor(match run.is_bag_full() {
                    true => REFUSED,
                    false if is_heavy => ACCENT,
                    false => TEXT,
                }));
                let slows = if is_heavy { ", heavy" } else { "" };
                format!("{carried} of {room}{slows}")
            }
            Readout::Store(index) => [run.coal, run.wood, run.scrap][index].to_string(),
            Readout::Sound => {
                let (_, word, wanted) = sound(&run);
                color.set_if_neq(TextColor(wanted));
                format!("SOUND  {word}")
            }
            Readout::Ice => {
                let (_, word, wanted) = ice(&run, &own);
                color.set_if_neq(TextColor(wanted));
                format!("ICE  {word}")
            }
            Readout::Level => format!("Level {}", run.me.level),
            Readout::Goal => run.ticket().map_or(String::new(), |wish| wish.name(&run)),
            Readout::Ready => run
                .ticket()
                .map_or(String::new(), |wish| wish.ready(&run).into()),
            Readout::Pieces(index) => run.ticket().map_or(String::new(), |wish| {
                let (_, there, cost) = wish.pieces(&run)[index];
                format!("{there}/{cost}")
            }),
            Readout::Flares => run.me.flares.to_string(),
            Readout::Rounds => {
                let spare = run.me.rounds;
                let (line, is_dry) = match run.me.gun() {
                    Some(_) if run.me.loading > 0.0 => (format!("... / {spare}"), true),
                    Some(held) => (format!("{} / {spare}", held.loaded), held.loaded == 0),
                    None => (String::new(), false),
                };
                color.set_if_neq(TextColor(if is_dry { REFUSED } else { TEXT }));
                line
            }
            Readout::Slot(slot) => {
                let is_held = run.me.hand == slot;
                color.set_if_neq(TextColor(if is_held { ACCENT } else { DIM }));
                (slot + 1).to_string()
            }
            Readout::Speaker(line) => {
                match message.lines.get(line).and_then(|(said, _)| said.speaker) {
                    Some(speaker) => speaker.into(),
                    None => continue,
                }
            }
            Readout::Message(line) => {
                let is_newest = line + 1 == message.lines.len();
                color.set_if_neq(TextColor(if is_newest { TEXT } else { DIM }));
                match message.lines.get(line) {
                    Some((said, _)) => said.line.clone(),
                    None => continue,
                }
            }
            // The last one stays while it fades.
            Readout::BannerTitle | Readout::BannerLine => {
                let shown = banner.of(own.player.who).filter(|it| it.gun.is_none());
                let Some(notice) = shown else { continue };
                if *readout == Readout::BannerLine {
                    show(&mut node, !notice.line.is_empty());
                    notice.line.clone()
                } else {
                    let wanted = if notice.is_bad { REFUSED } else { ACCENT };
                    color.set_if_neq(TextColor(wanted));
                    notice.title.clone()
                }
            }
            Readout::EndingTitle => {
                let has_won = run.ending == Some(Ending::TookTheCore);
                color.set_if_neq(TextColor(if has_won { ACCENT } else { REFUSED }));
                run.ending
                    .map_or("", |ending| ending_title(ending, &run))
                    .into()
            }
            Readout::Ending => run
                .ending
                .map_or(String::new(), |ending| last_words(ending, &run)),
            Readout::Legacy => legacy::reward(&run, &party),
        };
        put(&mut text, line);
    }
}

fn ending_title(ending: Ending, run: &Run) -> &'static str {
    match ending {
        Ending::Frozen | Ending::Killed => match run.worst_tolls().first() {
            Some((Toll::Strangers, _)) => "TORN OPEN",
            Some((Toll::Wound, _)) => "BLED OUT",
            Some((Toll::Boiler, _)) => "SCALDED",
            Some((Toll::Drain, _)) => "DRAINED",
            _ => "FROZEN",
        },
        Ending::CarriedOff => "CARRIED OFF",
        Ending::LeftBehind => "LEFT BEHIND",
        Ending::TookTheCore => "THE CORE IS HOME",
        Ending::Retired => "END OF THE LINE",
        Ending::GaveUp => "GIVEN UP",
    }
}

/// What sat in the car and drew the warmth out of it.
fn drain(run: &Run) -> String {
    if run.me.rider.is_some() {
        return "what was on your back".into();
    }
    match run.haunt() {
        Some(Haunt::Cold { thing }) => run.belonging(thing).map_or("something".into(), |thing| {
            format!("the {}", thing.kind.make().name)
        }),
        _ => "something".into(),
    }
}

fn last_words(ending: Ending, run: &Run) -> String {
    let story = match ending {
        Ending::Frozen if run.worst_tolls().first().map(|(toll, _)| *toll) == Some(Toll::Drain) => {
            "The stove was still burning. You sat beside it.\nThe frost had started somewhere else."
        }
        Ending::Frozen => {
            "You sit down and feel warm. A train stops for you.\nSomebody in it needs a coat."
        }
        Ending::Killed => "They carry what is left to the engine.\nThere is a free seat.",
        Ending::CarriedOff => {
            "The tracks part. Your lamp gets smaller.\nHe shows you how the stove works."
        }
        Ending::LeftBehind => {
            "The train gets smaller. Then you only hear it.\nBehind you somebody shuts a door."
        }
        Ending::TookTheCore => "One window lights up.\nThen another.",
        Ending::Retired => {
            "You pull the brake and hang up your coat.\nThe next crew takes the night shift."
        }
        Ending::GaveUp => {
            "You shut the door of the stove and let it go out.\nIt gets quiet. Then a horn."
        }
    };
    let taken: Vec<String> = run
        .worst_tolls()
        .into_iter()
        .map(|(toll, taken)| {
            let who = match toll {
                Toll::Cold => "the cold",
                Toll::Drain => return format!("{} in your car {taken:.0}", drain(run)),
                Toll::Strangers => "strangers",
                Toll::Wound => "your wound",
                Toll::Boiler => "the boiler",
            };
            format!("{who} {taken:.0}")
        })
        .collect();
    let story = match ending {
        Ending::Frozen | Ending::Killed => {
            format!("{story}\n\nWarmth taken by {}.", taken.join(", "))
        }
        _ => story.into(),
    };
    let tally = &run.tally;
    if ending == Ending::TookTheCore {
        return format!(
            "{story}\nStops {}   Bosses {}   Kills {}   Coal burned {}",
            run.trips,
            run.bosses_beaten.len(),
            tally.kills,
            tally.coal_burnt
        );
    }
    let next = "The next one will find you behind them.";
    format!(
        "{story}\n{next}\n\nStops {}   Kills {}   Cars cut {}\nCoal burned {}   Level {}   Best {}",
        run.trips,
        tally.kills,
        tally.cars_cut,
        tally.coal_burnt,
        run.me.level,
        run.legacy.best_level.max(run.top_level()),
    )
}

pub fn offer_prompts(
    keys: Res<ButtonInput<KeyCode>>,
    ground: Res<crate::ground::Ground>,
    sites: Query<(&crate::expedition::shelters::Burner, &Pos)>,
    screen: Res<State<Screen>>,
    (run, motion): (Res<Run>, Res<Motion>),
    own: Res<Own>,
    menu: Res<Menu>,
    mut parts: Query<(
        &PromptPart,
        &mut Node,
        Option<&mut Text>,
        Option<&mut TextColor>,
        Option<&mut Cap>,
    )>,
) {
    let target = &own.target;
    // Whoever has been left behind stands where somebody else is, and cannot do anything there.
    let is_gone = run.is_gone(own.player.who);
    let looking = (run.is_docked() && keys.pressed(KeyCode::KeyG))
        || crate::tryout::watching_boss(&run)
        || run.tries.flying;
    let prompts = if looking || menu.is_open() || is_gone || *screen.get() != Screen::Playing {
        Vec::new()
    } else if let Some(placing) = own.player.placing {
        placing_prompts(&run, placing)
    } else {
        let mut line = prompts(target, &run, &motion, &own.player);
        if line.is_empty()
            && let Some(prompt) = crate::expedition::shelters::prompt(&run, &own, &ground, &sites)
        {
            line.push(prompt);
        }
        line
    };
    for (part, mut node, text, color, cap) in &mut parts {
        let (PromptPart::Whole(slot)
        | PromptPart::Hold(slot)
        | PromptPart::Cap(slot)
        | PromptPart::Filling(slot)
        | PromptPart::Letter(slot)
        | PromptPart::Label(slot)) = *part;
        let prompt = prompts.get(slot);
        if let PromptPart::Whole(_) = part {
            show(&mut node, prompt.is_some());
        }
        let Some(prompt) = prompt else { continue };
        match part {
            PromptPart::Whole(_) => {}
            PromptPart::Hold(_) => show(&mut node, prompt.is_held),
            PromptPart::Cap(_) => {
                if let Some(mut cap) = cap {
                    cap.set_if_neq(Cap {
                        press: Some(prompt.button.press()),
                        is_held: prompt.is_held,
                        is_refused: prompt.is_refused,
                    });
                }
            }
            PromptPart::Filling(_) => {
                let share = if target.held_by == Some(prompt.button) {
                    target.held.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let width = percent(share * 100.0);
                if node.width != width {
                    node.width = width;
                }
            }
            PromptPart::Letter(_) => {
                if let Some(mut text) = text {
                    let name = match prompt.button.press() {
                        Physical::Key(code) => key(code),
                        Physical::Mouse(_) => String::new(),
                    };
                    put(&mut text, name);
                }
            }
            PromptPart::Label(_) => {
                if let (Some(mut text), Some(mut color)) = (text, color) {
                    put(&mut text, prompt.label.clone());
                    color.set_if_neq(TextColor(if prompt.is_refused { DIM } else { TEXT }));
                }
            }
        }
    }
}

impl Cap {
    fn state(
        &self,
        keys: &ButtonInput<KeyCode>,
        buttons: &ButtonInput<MouseButton>,
        is_hovered: bool,
    ) -> CapState {
        let is_down = match self.press {
            Some(Physical::Key(key)) => keys.pressed(key) || keys.just_pressed(key),
            Some(Physical::Mouse(button)) => buttons.pressed(button),
            None => false,
        };
        match self {
            Cap {
                is_refused: true, ..
            } => CapState::Dead,
            _ if is_down => CapState::Down,
            _ if is_hovered => CapState::Hovered,
            _ => CapState::Ready,
        }
    }

    fn plate(&self, state: CapState) -> Plate {
        match self.press {
            Some(Physical::Mouse(button)) => Plate::Mouse {
                is_right: button == MouseButton::Right,
                state,
            },
            _ => Plate::Cap(state),
        }
    }
}

pub fn fill_bars(
    run: Res<Run>,
    own: Res<Own>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor)>,
) {
    for (bar, mut node, mut color) in &mut bars {
        let (share, wanted) = match bar {
            Bar::Boiler if run.fire.pressure > TOO_HOT => (run.fire.pressure, REFUSED),
            Bar::Boiler => (run.fire.pressure, FIRE),
            Bar::Embers => (run.me.embers as f32 / run.embers_needed() as f32, EMBERS),
            Bar::Sound => {
                let (share, _, wanted) = sound(&run);
                (share, wanted)
            }
            Bar::Ice => {
                let (danger, _, wanted) = ice(&run, &own);
                (danger, wanted)
            }
        };
        let width = percent((share.min(1.0) * 100.0).round());
        if node.width != width {
            node.width = width;
        }
        color.set_if_neq(BackgroundColor(wanted));
    }
}

pub fn show_icons(
    run: Res<Run>,
    art: Res<Art>,
    mut icons: Query<(&Icon, &mut ImageNode, &mut Node)>,
) {
    for (icon, mut picture, mut node) in &mut icons {
        let wanted = match *icon {
            Icon::Slot(slot) => run.me.slots[slot].map(icons::Icon::from),
            Icon::Goal => run.ticket().map(|wish| wish.icon(&run)),
        };
        show(&mut node, wanted.is_some());
        let image = wanted.map_or_else(default, |icon| art.icon(icon));
        if picture.image != image {
            picture.image = image;
        }
        if let Icon::Slot(slot) = *icon {
            let solid = if run.me.hand == slot { 1.0 } else { 0.45 };
            let color = Color::WHITE.with_alpha(solid);
            if picture.color != color {
                picture.color = color;
            }
        }
    }
}

/// Knows where places of the world are on the screen.
#[derive(SystemParam)]
pub struct Sight<'w, 's> {
    eyes: Res<'w, Eyes>,
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    ui_scale: Res<'w, UiScale>,
    above: Single<'w, 's, &'static Transform, With<WorldCamera>>,
    head: Single<'w, 's, (&'static Transform, &'static Projection), With<EyeCamera>>,
}

impl Sight<'_, '_> {
    /// Measured from the middle of the screen, in pixels of the interface.
    fn on_screen(&self, at: Pos) -> Vec2 {
        if *self.eyes == Eyes::Own {
            let (camera, lens) = *self.head;
            return in_the_picture(in_space(at.tile, at.height), camera, lens) * self.half();
        }
        let canvas_pixel = zoom(self.window.physical_size()) / self.window.scale_factor();
        let offset = project(at.tile, at.height) - self.above.translation.truncate();
        Vec2::new(offset.x, -offset.y) * canvas_pixel / self.ui_scale.0
    }

    /// The same for words over a thing. What one looks at oneself is so close that they would lie beyond the
    /// edge.
    fn over(&self, at: Pos) -> Vec2 {
        let place = self.on_screen(at);
        if *self.eyes == Eyes::Above {
            return place;
        }
        let half = self.half();
        place.clamp(half * Vec2::new(-0.5, -0.5), half * Vec2::new(0.5, 0.2))
    }

    /// From the middle of the screen to its lower right corner.
    fn half(&self) -> Vec2 {
        self.window.size() / self.ui_scale.0 / 2.0
    }
}

pub fn show_gains(
    time: Res<Time<Real>>,
    screen: Res<State<Screen>>,
    sight: Sight,
    mut gains: MessageReader<Gain>,
    mut shown: Local<Option<(Pos, f32)>>,
    label: Single<
        (
            &mut UiTransform,
            &mut Visibility,
            &ComputedNode,
            &mut Text,
            &mut TextColor,
        ),
        With<Gained>,
    >,
) {
    const LASTS: f32 = 1.1;
    const RISES: f32 = 16.0;
    let (mut transform, mut visibility, node, mut text, mut color) = label.into_inner();
    if let Some(gain) = gains.read().last() {
        put(&mut text, gain.line.clone());
        *shown = Some((gain.at, 0.0));
    }
    if let Some((_, age)) = &mut *shown {
        *age += time.delta_secs();
    }
    let is_playing = *screen.get() == Screen::Playing;
    *shown = shown.filter(|(_, age)| *age < LASTS && is_playing);
    visibility.set_if_neq(visible_if(shown.is_some()));
    let Some((from, age)) = *shown else {
        return;
    };
    let share = age / LASTS;
    let at = Pos {
        height: from.height + 44.0 + RISES * share.sqrt(),
        ..from
    };
    let size = node.size() * node.inverse_scale_factor();
    let place = (sight.over(at) - size / 2.0).round();
    transform.set_if_neq(UiTransform::from_translation(Val2::px(place.x, place.y)));
    let faded = ACCENT.with_alpha(((1.0 - share) * 3.0).min(1.0));
    color.set_if_neq(TextColor(faded));
}

pub fn show_landing(
    own: Res<Own>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    sight: Sight,
    landing: Single<(&mut UiTransform, &mut Visibility), With<Landing>>,
) {
    let (mut transform, mut visibility) = landing.into_inner();
    let crossing = own
        .target
        .crossing
        .filter(|_| *screen.get() == Screen::Playing && !menu.is_open());
    visibility.set_if_neq(visible_if(crossing.is_some()));
    if let Some(crossing) = crossing {
        let center = sight.on_screen(crossing.landing());
        let at = (center - enamel::LANDING_SIZE.as_vec2() / 2.0).round();
        transform.set_if_neq(UiTransform::from_translation(Val2::px(at.x, at.y)));
    }
}

/// Show missing materials at the work site and keep the stove or whistle marker on screen.
pub fn point_out(
    time: Res<Time<Real>>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    own: Res<Own>,
    menu: Res<Menu>,
    sight: Sight,
    places: Query<(&Action, &Pos)>,
    marker: Single<(&mut UiTransform, &mut Visibility), With<Marker>>,
    need: Single<
        (
            &mut UiTransform,
            &mut Visibility,
            &ComputedNode,
            &mut Text,
            &mut TextColor,
        ),
        (With<Need>, Without<Marker>),
    >,
) {
    let half = sight.half();
    let on_screen = |tile, height| sight.on_screen(Pos::at(tile, height));
    let is_playing = *screen.get() == Screen::Playing && !menu.is_open();

    let (mut transform, mut visibility, node, mut text, mut color) = need.into_inner();
    let needs = || match own.target.mouth {
        Some(Mouth::Socket(socket)) => Some((missing(&run, socket)?, own.target.at, PLAN)),
        _ => None,
    };
    // What does not fit says why, right where it is held up.
    let refused = own.player.placing.and_then(|placing| {
        let at = placing.place.pos(placing.kind(&run)?).tile;
        Some((placing.refused?.to_owned(), at, REFUSED))
    });
    let wanted = refused.or_else(needs).filter(|_| is_playing);
    visibility.set_if_neq(visible_if(wanted.is_some()));
    if let Some((line, at, tint)) = wanted {
        put(&mut text, line);
        color.set_if_neq(TextColor(tint));
        let size = node.size() * node.inverse_scale_factor();
        let place = (sight.over(Pos::at(at, 66.0)) - size / 2.0).round();
        transform.set_if_neq(UiTransform::from_translation(Val2::px(place.x, place.y)));
    }

    let (mut transform, mut visibility) = marker.into_inner();
    let place = marked(&run, own.player.aboard)
        .filter(|&place| is_playing && (place != Action::Board || own.target.crossing.is_none()))
        .and_then(|place| {
            places
                .iter()
                .filter(|(action, _)| **action == place)
                .min_by_key(|(_, at)| FloatOrd(at.tile.distance_squared(own.tile)))
        });
    visibility.set_if_neq(visible_if(place.is_some()));
    let Some((action, at)) = place else {
        return;
    };
    let above = if *action == Action::Board { 48. } else { 42. };
    let wanted = on_screen(at.tile, at.height + above);
    let shown = wanted.clamp(
        Vec2::new(12.0, 52.0) - half,
        half - Vec2::new(12.0, BOTTOM_HEIGHT),
    );
    let quarter_turns = match wanted - shown {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_earned_comes_one_by_one() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Opening>()
            .init_resource::<Message>()
            .add_message::<Say>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(50),
            ))
            .add_systems(Update, hear);
        let earned = |line: &str| Say {
            line: line.into(),
            speaker: Some("ACHIEVED"),
        };
        let shown = |app: &App| -> Vec<String> {
            let lines = &app.world().resource::<Message>().lines;
            lines.iter().map(|(say, _)| say.line.clone()).collect()
        };
        let wait = |app: &mut App, frames: usize| (0..frames).for_each(|_| app.update());

        app.world_mut().write_message(earned("one"));
        app.world_mut().write_message(earned("two"));
        wait(&mut app, 2);
        assert_eq!(shown(&app), ["one"]);
        wait(&mut app, 60);
        assert_eq!(shown(&app), ["two"]);
    }
}
