//! What the screen says about the other player.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    ACCENT, Font, REFUSED, TEXT, choice, enamel::Plate, lettering, on_screen, placed, put, show,
};
use crate::{
    menu::Menu,
    own::Own,
    party::Party,
    run::{Run, Screen},
    view::WorldCamera,
};

/// Where the other one is, once they are out of the picture or lie there.
#[derive(Component)]
pub struct Whereabouts;

/// The game stands still because nothing comes from them.
#[derive(Component)]
pub struct Waiting;

/// Pixels between the name and the edge of the picture.
const EDGE: Vec2 = Vec2::new(24.0, 44.0);

pub fn spawn_friend(commands: &mut Commands, font: &Font) {
    commands.spawn((
        Whereabouts,
        Visibility::Hidden,
        lettering(font, "", 1.0, TEXT),
        placed(Node {
            left: percent(50),
            top: percent(50),
            ..default()
        }),
    ));
    commands
        .spawn((
            Waiting,
            Plate::Page.node(),
            placed(Node {
                display: Display::None,
                left: px(10),
                top: px(60),
                padding: UiRect::all(px(8)),
                column_gap: px(8),
                ..default()
            }),
        ))
        .with_children(|plate| {
            plate.spawn(lettering(font, "Waiting for your friend", 1.0, TEXT));
            choice(plate, font, "ESC", "Leave", ACCENT);
        });
}

pub fn show_waiting(party: Res<Party>, mut waiting: Single<&mut Node, With<Waiting>>) {
    show(&mut waiting, party.is_waiting());
}

pub fn point_to_the_friend(
    run: Res<Run>,
    own: Res<Own>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    ui_scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Transform, With<WorldCamera>>,
    label: Single<
        (
            &mut UiTransform,
            &mut Visibility,
            &ComputedNode,
            &mut Text,
            &mut TextColor,
        ),
        With<Whereabouts>,
    >,
) {
    let (mut transform, mut visibility, node, mut text, mut color) = label.into_inner();
    let is_playing = *screen.get() == Screen::Playing && !menu.is_open();
    let is_lying = run
        .mate
        .as_ref()
        .is_some_and(|mate| mate.person.fallen.is_some());
    let half = window.size() / ui_scale.0 / 2.0;
    let shown = own.mate.filter(|_| is_playing).and_then(|mut at| {
        at.height += 48.0;
        let wanted = on_screen(at, &window, &ui_scale, &camera);
        let inside = wanted.clamp(EDGE - half, half - EDGE);
        (wanted != inside || is_lying).then_some(inside)
    });
    visibility.set_if_neq(match shown {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    let Some(shown) = shown else { return };
    let words = if is_lying {
        "Your friend is down"
    } else {
        "Your friend"
    };
    put(&mut text, words.into());
    color.set_if_neq(TextColor(if is_lying { REFUSED } else { TEXT }));
    let size = node.size() * node.inverse_scale_factor();
    let edge = (half - size / 2.0).max(Vec2::ZERO);
    let place = (shown.clamp(-edge, edge) - size / 2.0).round();
    transform.set_if_neq(UiTransform::from_translation(Val2::px(place.x, place.y)));
}
