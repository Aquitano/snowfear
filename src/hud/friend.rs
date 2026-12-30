//! What the screen says about the others: who is here, where they are, and whom everybody waits for.

use bevy::prelude::*;

use super::{
    ACCENT, Cap, DIM, Fine, Font, REFUSED, RIGHT, Sight, TEXT, apart, cap, choice, column,
    enamel::{Plate, arrow},
    lettering, placed,
    pointer::Presses,
    portrait::Portrait,
    put, row, show,
    warmth::Dial,
};
use crate::{
    eyes::Eyes,
    intro::Opening,
    iso::Pos,
    menu::Menu,
    own::Own,
    party::Party,
    player::Player,
    run::{Run, SEATS, Screen},
};

/// Everybody keeps the colour of their seat for the whole round. None of them is the red of whoever
/// lies there.
pub const SEAT_COLORS: [Color; SEATS] = [
    Color::srgb(0.98, 0.86, 0.50),
    Color::srgb(0.56, 0.82, 1.0),
    Color::srgb(0.62, 0.92, 0.56),
    Color::srgb(0.92, 0.70, 1.0),
];

/// Where the one from this seat is, once they are out of the picture or lie there.
#[derive(Component)]
pub struct Whereabouts(usize);

#[derive(Component)]
pub struct Name;

/// The button that frees them from what sits on their back.
#[derive(Component)]
pub struct Frees;

/// Points out of the picture. One for each of `WAYS`.
#[derive(Component)]
pub struct Arrow([Handle<Image>; WAYS.len()]);

const WAYS: [IVec2; 8] = [
    IVec2::new(1, 0),
    IVec2::new(1, 1),
    IVec2::new(0, 1),
    IVec2::new(-1, 1),
    IVec2::new(-1, 0),
    IVec2::new(-1, -1),
    IVec2::new(0, -1),
    IVec2::new(1, -1),
];

/// The game stands still because nothing comes from somebody.
#[derive(Component)]
pub struct Waiting;

#[derive(Component)]
pub struct WaitsFor;

/// What ESC does meanwhile, for the host or for a guest.
#[derive(Component)]
pub struct WayOut {
    is_for_the_host: bool,
}

/// Pixels between the name and the edge of the picture.
const EDGE: Vec2 = Vec2::new(24.0, 44.0);

pub fn spawn_friend(commands: &mut Commands, font: &Font, images: &mut Assets<Image>) {
    let arrows = WAYS.map(|way| images.add(arrow(way)));
    for who in 0..SEATS {
        commands
            .spawn((
                Whereabouts(who),
                Fine,
                Visibility::Hidden,
                placed(Node {
                    left: percent(50),
                    top: percent(50),
                    ..row(3.0)
                }),
            ))
            .with_children(|label| {
                label.spawn((Arrow(arrows.clone()), ImageNode::new(arrows[0].clone())));
                label
                    .spawn((Frees, Node::default()))
                    .with_children(|button| cap(button, font, RIGHT));
                label.spawn((Name, lettering(font, "", 1.0, TEXT)));
            });
    }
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
            plate.spawn((WaitsFor, lettering(font, "", 1.0, TEXT)));
            for (is_for_the_host, words) in [(false, "Leave"), (true, "Go on without them")] {
                plate
                    .spawn((WayOut { is_for_the_host }, Node::default()))
                    .with_children(|way| choice(way, font, "ESC", words, ACCENT));
            }
        });
}

/// The seat of whoever keeps everybody waiting.
fn waits_for(party: &Party, run: &Run) -> Option<usize> {
    party.waits_for().filter(|who| run.person(*who).is_some())
}

pub fn show_waiting(
    party: Res<Party>,
    run: Res<Run>,
    mut waiting: Single<&mut Node, With<Waiting>>,
    mut line: Single<&mut Text, With<WaitsFor>>,
    mut ways_out: Query<(&WayOut, &mut Node), Without<Waiting>>,
) {
    let late = waits_for(&party, &run);
    show(&mut waiting, late.is_some());
    if let Some(who) = late {
        put(&mut line, format!("Waiting for the {}", run.name(who)));
        for (way, mut node) in &mut ways_out {
            // The host is asked only once it is more than a hiccup.
            let is_open = match way.is_for_the_host {
                true => party.can_go_on_without().is_some(),
                false => !party.is_host(),
            };
            show(&mut node, is_open);
        }
    }
}

/// Pushed towards the middle of the picture until it lies on nothing that is there already.
fn clear_of(mut label: Rect, others: &[Rect]) -> Rect {
    let is_above = label.center().y < 0.0;
    let height = label.height();
    while let Some(other) = others.iter().find(|it| !it.intersect(label).is_empty()) {
        (label.min.y, label.max.y) = match is_above {
            true => (other.max.y, other.max.y + height),
            false => (other.min.y - height, other.min.y),
        };
    }
    label
}

pub fn point_to_the_friends(
    run: Res<Run>,
    own: Res<Own>,
    opening: Res<Opening>,
    menu: Res<Menu>,
    screen: Res<State<Screen>>,
    sight: Sight,
    players: Query<&Player>,
    mut labels: Query<(
        &Whereabouts,
        &mut UiTransform,
        &mut Visibility,
        &ComputedNode,
        &Children,
    )>,
    mut arrows: Query<(&Arrow, &mut ImageNode, &mut Node)>,
    mut buttons: Query<&mut Node, (With<Frees>, Without<Arrow>)>,
    mut names: Query<(&mut Text, &mut TextColor), With<Name>>,
    // A key lies on a plate, or on one of these labels, which must not make way for itself.
    instruments: Query<
        (&ComputedNode, &UiGlobalTransform),
        (Or<(With<Plate>, With<Dial>)>, Without<Cap>),
    >,
) {
    let is_playing = *screen.get() == Screen::Playing && !menu.is_open();
    let is_down = run
        .person(own.player.who)
        .is_none_or(|it| it.fallen.is_some());
    let half = sight.half();
    let mut placed: Vec<Rect> = instruments
        .iter()
        .filter(|(node, _)| node.size().min_element() > 0.0)
        .map(|(node, at)| {
            let scale = node.inverse_scale_factor();
            Rect::from_center_size(at.translation * scale - half, node.size() * scale)
        })
        .collect();
    let mut labels: Vec<_> = labels.iter_mut().collect();
    labels.sort_by_key(|(it, ..)| it.0);
    for (Whereabouts(who), mut transform, mut visibility, computed, parts) in labels {
        // There is nothing to see yet where somebody who was left behind will lie.
        let at = own
            .others
            .iter()
            .find(|(other, _)| other == who && !run.is_gone(*who));
        let is_lying = run.person(*who).is_some_and(|it| it.fallen.is_some());
        // They do not see it themselves. It is said to whoever can get at it.
        let is_ridden = run.person(*who).is_some_and(|it| it.rider.is_some())
            && !is_down
            && players
                .iter()
                .any(|it| it.who == *who && it.aboard == own.player.aboard);
        let shown = at.filter(|_| is_playing).and_then(|(_, at)| {
            let up = match *sight.eyes {
                // Over what looks over their shoulder.
                Eyes::Above if is_ridden => 66.0,
                // Whoever stands close enough to strike does not see over their head.
                Eyes::Own if is_ridden => 34.0,
                _ => 48.0,
            };
            let above = Pos {
                height: at.height + up,
                ..*at
            };
            let wanted = sight.on_screen(above);
            let inside = wanted.clamp(EDGE - half, half - EDGE);
            (wanted != inside || is_lying || is_ridden).then_some((wanted, inside))
        });
        let Some((wanted, inside)) = shown.filter(|_| !opening.is_on()) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let out = wanted - inside;
        let way = IVec2::new(
            i32::from(out.x > 0.0) - i32::from(out.x < 0.0),
            i32::from(out.y > 0.0) - i32::from(out.y < 0.0),
        );
        let is_to_free = is_ridden && way == IVec2::ZERO;
        let color = match () {
            () if is_lying => REFUSED,
            () if is_to_free => ACCENT,
            () => SEAT_COLORS[*who],
        };
        for part in parts {
            if let Ok((Arrow(ways), mut image, mut node)) = arrows.get_mut(*part) {
                let points = WAYS.iter().position(|it| *it == way);
                show(&mut node, points.is_some());
                if let Some(points) = points.filter(|it| image.image != ways[*it]) {
                    image.image = ways[points].clone();
                }
                if image.color != color {
                    image.color = color;
                }
            }
            if let Ok(mut node) = buttons.get_mut(*part) {
                show(&mut node, is_to_free);
            }
            if let Ok((mut text, mut tint)) = names.get_mut(*part) {
                let line = match () {
                    () if is_to_free => "Knock it off with the bar".into(),
                    () if is_lying => format!("The {} is down", run.name(*who)),
                    () => format!("The {}", run.name(*who)),
                };
                put(&mut text, line);
                tint.set_if_neq(TextColor(color));
            }
        }
        let size = computed.size() * computed.inverse_scale_factor();
        let edge = (half - size / 2.0).max(Vec2::ZERO);
        let label = Rect::from_center_size(inside.clamp(-edge, edge), size);
        let label = clear_of(label, &placed);
        placed.push(label);
        let place = label.min.round();
        transform.set_if_neq(UiTransform::from_translation(Val2::px(place.x, place.y)));
    }
}

/// The row of places on the title page.
#[derive(Component)]
pub struct Places;

/// The line in their colour under it.
#[derive(Component)]
pub struct Stripe(usize);

#[derive(Component)]
pub struct HowMany;

#[derive(Component)]
pub struct MySkin;

/// There is no room for it beside the places.
#[derive(Component)]
pub struct OnlyAlone;

/// High enough for whatever somebody has on their head.
const PLACE: Vec2 = Vec2::new(35.0, 63.0);

pub fn spawn_places(room: &mut ChildSpawnerCommands, font: &Font) {
    room.spawn((
        Places,
        Plate::Page.node(),
        Node {
            display: Display::None,
            padding: UiRect::axes(px(8), px(11)),
            margin: UiRect::right(px(6)),
            ..column(6.0)
        },
    ))
    .with_children(|places| {
        places.spawn((HowMany, lettering(font, "", 1.0, TEXT)));
        places.spawn(apart(3.0)).with_children(|row| {
            for (who, color) in SEAT_COLORS.into_iter().enumerate() {
                row.spawn((
                    Plate::Socket.node(),
                    Node {
                        width: px(PLACE.x),
                        height: px(PLACE.y),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .with_children(|place| {
                    let node = placed(Node::default());
                    place.spawn((Portrait::Seat(who), ImageNode::default(), node));
                    place.spawn((
                        Stripe(who),
                        BorderColor::all(color),
                        placed(Node {
                            left: px(1),
                            right: px(1),
                            top: px(1),
                            bottom: px(1),
                            ..default()
                        }),
                    ));
                });
            }
        });
        places
            .spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(3.0)
            })
            .with_children(|controls| {
                controls
                    .spawn((Presses(Some(KeyCode::KeyA)), Node::default()))
                    .with_children(|key| cap(key, font, "A"));
                controls.spawn((MySkin, lettering(font, "", 1.0, TEXT)));
                controls
                    .spawn((Presses(Some(KeyCode::KeyD)), Node::default()))
                    .with_children(|key| cap(key, font, "D"));
            });
        places.spawn(lettering(font, "Late arrivals play next round.", 1.0, DIM));
    });
}

/// Who is here, on the pages before a round.
pub fn show_places(
    run: Res<Run>,
    party: Res<Party>,
    mut places: Query<(&mut Node, Has<OnlyAlone>), Or<(With<Places>, With<OnlyAlone>)>>,
    mut stripes: Query<(&Stripe, &mut Node), (Without<Places>, Without<OnlyAlone>)>,
    mut count: Query<&mut Text, With<HowMany>>,
    mut mine: Query<(&mut Text, &mut TextColor), (With<MySkin>, Without<HowMany>)>,
) {
    let players = run.players();
    for (mut node, is_only_alone) in &mut places {
        show(&mut node, (players == 1) == is_only_alone);
    }
    if players < 2 {
        return;
    }
    for mut text in &mut count {
        put(&mut text, format!("Crew    {players} of {SEATS} are here"));
    }
    for (mut text, mut color) in &mut mine {
        put(&mut text, format!("Your skin    {}", run.name(party.me)));
        color.set_if_neq(TextColor(SEAT_COLORS[party.me]));
    }
    let skins = run.skins();
    for (Stripe(who), mut node) in &mut stripes {
        show(&mut node, skins[*who].is_some());
        let mut border = UiRect::bottom(px(2));
        if *who == party.me {
            border = UiRect::all(px(2));
        }
        if node.border != border {
            node.border = border;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_on_the_same_spot_can_all_be_read() {
        let size = Vec2::new(60.0, 12.0);
        for height in [-100.0, 0.0, 100.0] {
            let mut placed: Vec<Rect> = Vec::new();
            for _ in 1..SEATS {
                let label = Rect::from_center_size(Vec2::new(150.0, height), size);
                let label = clear_of(label, &placed);
                assert!(placed.iter().all(|it| it.intersect(label).is_empty()));
                assert!(label.center().y.abs() <= 110.0, "towards the middle");
                placed.push(label);
            }
        }
    }
}
