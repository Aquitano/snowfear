//! The mouse on the interface. Everything that shows a key can be clicked, which presses that key.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    Cap,
    enamel::Plate,
    lists::Loud,
    pages::{Pick, Sheet},
};
use crate::{
    menu::{Menu, MenuKind, Mouse},
    run::Screen,
    sound::By,
    volume::Volume,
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
    // While somebody plays, every click belongs to the world.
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
            let is_seen_through = matches!(plate, Plate::Cap(_) | Plate::Mouse { .. })
                || presses == Some(&Presses(None));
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
    pointer: Res<Pointer>,
    mut moves: MessageReader<CursorMoved>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    sheet: Option<Single<(&ComputedNode, &UiGlobalTransform), With<Sheet>>>,
    menu: Res<Menu>,
    mut mouse: ResMut<Mouse>,
    mut open_for: Local<(Option<MenuKind>, f32)>,
) {
    *open_for = match open_for.0 == menu.kind {
        true => (menu.kind, open_for.1 + time.delta_secs()),
        false => (menu.kind, 0.0),
    };
    let moved = moves.read().count() > 0;
    let clicked = buttons.just_pressed(MouseButton::Left)
        && (menu.kind.is_none() || open_for.1 > DOUBLE_CLICK);
    let at = window.physical_cursor_position();
    *mouse = Mouse {
        // A button can lie over a row that it has nothing to do with.
        row: at
            .filter(|_| (moved || clicked) && pointer.over.is_none())
            .and_then(|at| {
                picks
                    .iter()
                    .find(|(_, node, place)| node.contains_point(**place, at))
                    .map(|(pick, ..)| pick.0)
            }),
        clicked,
        beside: at.zip(sheet).is_some_and(|(at, sheet)| {
            let (node, place) = *sheet;
            !node.contains_point(*place, at)
        }),
        on_a_key: pointer.over.is_some(),
    };
}

/// A click on one of the bars makes it that loud. It goes no further, because the others need not know.
pub fn click_bars(
    window: Single<&Window, With<PrimaryWindow>>,
    bars: Query<(&Loud, &ComputedNode, &UiGlobalTransform)>,
    mut mouse: ResMut<Mouse>,
    mut volume: ResMut<Volume>,
    mut cues: MessageWriter<By>,
) {
    let at = window.physical_cursor_position().filter(|_| mouse.clicked);
    let hit = at.and_then(|at| {
        bars.iter()
            .find(|(_, node, place)| node.contains_point(**place, at))
    });
    if let Some((&Loud(dial, step), ..)) = hit {
        mouse.clicked = false;
        volume.set(dial, step);
        cues.write(dial.sample());
    }
}

/// The instruments lie partly under a page.
fn is_for_pages(presses: &Presses) -> bool {
    matches!(
        presses.0,
        Some(
            KeyCode::KeyA
                | KeyCode::KeyD
                | KeyCode::KeyE
                | KeyCode::KeyQ
                | KeyCode::Tab
                | KeyCode::Escape
                | KeyCode::Space
                | KeyCode::KeyM
                | KeyCode::KeyB
                | KeyCode::Minus
                | KeyCode::Equal
                | KeyCode::Digit1
                | KeyCode::Digit2
                | KeyCode::Digit3
                | KeyCode::Digit4
                | KeyCode::Digit5
                | KeyCode::Digit6
                | KeyCode::Digit7
                | KeyCode::Digit8
                | KeyCode::Digit9
                | KeyCode::Digit0
        )
    )
}

pub fn light_caps(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    mut caps: Query<(&Cap, &ChildOf, &mut Plate)>,
) {
    for (cap, parent, mut plate) in &mut caps {
        let is_hovered = pointer.over == Some(parent.0);
        plate.set_if_neq(cap.plate(cap.state(&keys, &buttons, is_hovered)));
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::{Affine2, DVec2};

    use super::*;
    use crate::volume::Dial;

    #[test]
    fn a_click_on_a_bar_sets_it_and_does_not_also_take_the_row() {
        let mut app = App::new();
        app.init_resource::<Volume>()
            .insert_resource(Mouse {
                clicked: true,
                ..default()
            })
            .add_message::<By>()
            .add_systems(Update, click_bars);
        let mut window = Window::default();
        window.set_physical_cursor_position(Some(DVec2::new(25.0, 5.0)));
        app.world_mut().spawn((window, PrimaryWindow));
        for step in 0..4_u8 {
            let node = ComputedNode {
                size: Vec2::splat(10.0),
                ..default()
            };
            let middle = Vec2::new(5.0 + 10.0 * f32::from(step), 5.0);
            let place = UiGlobalTransform::from(Affine2::from_translation(middle));
            app.world_mut()
                .spawn((Loud(Dial::Train, step), node, place));
        }
        app.update();
        assert_eq!(app.world().resource::<Volume>().step(Dial::Train), 2);
        assert!(!app.world().resource::<Mouse>().clicked);
    }
}
