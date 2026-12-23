//! The mouse on the interface. Everything that shows a key can be clicked, which presses that key.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    Cap,
    enamel::Plate,
    pages::{Pick, Sheet},
};
use crate::menu::{Menu, Mouse};

/// A click on this node presses the key, for as long as the button is down.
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
    #[expect(dead_code, reason = "clicks in the world do nothing yet")]
    pub fn is_taken(&self) -> bool {
        self.over_interface || self.pressed_on_interface
    }
}

pub fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<Menu>,
    plates: Query<(&ComputedNode, &UiGlobalTransform), With<Plate>>,
    buttons: Query<(Entity, &Presses, &ComputedNode, &UiGlobalTransform)>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut pointer: ResMut<Pointer>,
) {
    let at = window.physical_cursor_position();
    let is_over = |node: &ComputedNode, place: &UiGlobalTransform| {
        at.is_some_and(|at| node.contains_point(*place, at))
    };
    let over = buttons
        .iter()
        .find(|(_, presses, node, place)| presses.0.is_some() && is_over(node, place))
        .filter(|(_, presses, ..)| !menu.is_open() || is_for_pages(presses));
    pointer.over = over.map(|(entity, ..)| entity);
    pointer.over_interface =
        menu.is_open() || plates.iter().any(|(node, place)| is_over(node, place));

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

/// Finds out what the mouse does on the open page.
pub fn point_at_page(
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut moves: MessageReader<CursorMoved>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    sheet: Single<(&ComputedNode, &UiGlobalTransform), With<Sheet>>,
    mut mouse: ResMut<Mouse>,
) {
    let moved = moves.read().count() > 0;
    let clicked = buttons.just_pressed(MouseButton::Left);
    let at = window.physical_cursor_position();
    let (sheet, sheet_place) = *sheet;
    *mouse = Mouse {
        row: at.filter(|_| moved || clicked).and_then(|at| {
            picks
                .iter()
                .find(|(_, node, place)| node.contains_point(**place, at))
                .map(|(pick, ..)| pick.0)
        }),
        clicked,
        beside: at.is_some_and(|at| !sheet.contains_point(*sheet_place, at)),
    };
}

/// The belt lies partly under a page.
fn is_for_pages(presses: &Presses) -> bool {
    matches!(
        presses.0,
        Some(KeyCode::KeyE | KeyCode::KeyL | KeyCode::Escape | KeyCode::KeyM)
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
