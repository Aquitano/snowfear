//! The mouse on the interface. Everything that shows a key can be clicked, which presses that key.

use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    window::PrimaryWindow,
};

use super::{
    Cap,
    enamel::Plate,
    pages::{Pick, Sheet},
};
use crate::{
    menu::{Menu, Mouse},
    run::Screen,
};

/// The second half of a double click comes within this many seconds.
pub const DOUBLE_CLICK: f32 = 0.35;

/// A click on this node presses the key, for as long as the button is down. Without a key
/// a plate is only to be read, and the click goes to the world behind it.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct Presses(pub Option<KeyCode>);

#[derive(Resource, Default)]
pub struct Pointer {
    over_interface: bool,
    pressed_on_interface: bool,
    over: Option<Entity>,
    key_down: Option<KeyCode>,
}

impl Pointer {
    /// The world must leave this click alone. Holds until the button is up again, even if the click
    /// has closed the page it was meant for.
    pub fn is_taken(&self) -> bool {
        self.over_interface || self.pressed_on_interface
    }

    /// Whatever the button is doing now is spent, until it is up again.
    pub fn take(&mut self) {
        self.pressed_on_interface = true;
    }
}

pub fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    plates: Query<(&Plate, Option<&Presses>, &ComputedNode, &UiGlobalTransform)>,
    buttons: Query<(Entity, &Presses, &ComputedNode, &UiGlobalTransform)>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut pointer: ResMut<Pointer>,
) {
    // While somebody plays, every click is a shot.
    let is_in_the_world = *screen.get() == Screen::Playing && !menu.is_open();
    let at = window
        .physical_cursor_position()
        .filter(|_| !is_in_the_world);
    let is_over = |node: &ComputedNode, place: &UiGlobalTransform| {
        at.is_some_and(|at| node.contains_point(*place, at))
    };
    let over = buttons
        .iter()
        .find(|(_, presses, node, place)| presses.0.is_some() && is_over(node, place))
        .filter(|(_, presses, ..)| !menu.is_open() || is_for_pages(presses));
    pointer.over = over.map(|(entity, ..)| entity);
    pointer.over_interface = menu.is_open()
        || plates.iter().any(|(plate, presses, node, place)| {
            let is_seen_through = matches!(plate, Plate::Cap(_)) || presses == Some(&Presses(None));
            !is_seen_through && is_over(node, place)
        });

    if mouse.just_pressed(MouseButton::Left) {
        pointer.pressed_on_interface = pointer.over_interface;
        pointer.key_down = over.and_then(|(_, presses, ..)| presses.0);
        if let Some(key) = pointer.key_down {
            keys.press(key);
        }
    }
    if !mouse.pressed(MouseButton::Left) {
        pointer.pressed_on_interface = false;
        if let Some(key) = pointer.key_down.take() {
            keys.release(key);
        }
    }
}

/// Finds out what the mouse does on the open page. A double click that opens a page does not also
/// choose something on it.
pub fn point_at_page(
    time: Res<Time<Real>>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut moves: MessageReader<CursorMoved>,
    mut wheel: MessageReader<MouseWheel>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    sheet: Option<Single<(&ComputedNode, &UiGlobalTransform), With<Sheet>>>,
    mut mouse: ResMut<Mouse>,
    mut open_for: Local<f32>,
    mut turned: Local<f32>,
) {
    /// A browser counts pixels, and this many of them are a row.
    const PIXELS_PER_ROW: f32 = 40.0;
    for turn in wheel.read() {
        *turned -= match turn.unit {
            MouseScrollUnit::Line => turn.y,
            MouseScrollUnit::Pixel => turn.y / PIXELS_PER_ROW,
        };
    }
    let scroll = turned.trunc();
    *turned = if sheet.is_some() {
        *turned - scroll
    } else {
        0.0
    };
    *open_for = match sheet {
        Some(_) => *open_for + time.delta_secs(),
        None => 0.0,
    };
    let moved = moves.read().count() > 0;
    let clicked =
        buttons.just_pressed(MouseButton::Left) && (sheet.is_none() || *open_for > DOUBLE_CLICK);
    let at = window.physical_cursor_position();
    *mouse = Mouse {
        row: at.filter(|_| moved || clicked).and_then(|at| {
            picks
                .iter()
                .find(|(_, node, place)| node.contains_point(**place, at))
                .map(|(pick, ..)| pick.0)
        }),
        clicked,
        scroll: scroll as i32,
        beside: at.zip(sheet).is_some_and(|(at, sheet)| {
            let (node, place) = *sheet;
            !node.contains_point(*place, at)
        }),
    };
}

/// The instruments lie partly under a page.
fn is_for_pages(presses: &Presses) -> bool {
    matches!(
        presses.0,
        Some(
            KeyCode::KeyE
                | KeyCode::KeyD
                | KeyCode::Tab
                | KeyCode::Escape
                | KeyCode::KeyM
                | KeyCode::Digit1
                | KeyCode::Digit2
                | KeyCode::Digit3
        )
    )
}

pub fn light_caps(
    keys: Res<ButtonInput<KeyCode>>,
    pointer: Res<Pointer>,
    mut caps: Query<(&Cap, &ChildOf, &mut Plate)>,
) {
    for (cap, parent, mut plate) in &mut caps {
        let is_hovered = pointer.over == Some(parent.0);
        plate.set_if_neq(Plate::Cap(cap.state(&keys, is_hovered)));
    }
}
