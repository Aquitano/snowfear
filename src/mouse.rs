//! Where the pointer is in the world. The player looks there, and everything that is thrown, hit or
//! shot goes there.

use std::collections::HashMap;

use bevy::{
    input::InputSystems,
    prelude::*,
    sprite::Anchor,
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon},
};

use crate::{
    art::{SOLID, models::FLOOR, raster},
    feed::Feeding,
    hud::pointer::{Pointer, read_pointer},
    iso::{Layer, Pos, project, set_place, unproject},
    menu::Menu,
    own::Own,
    room::Item,
    run::Screen,
    steps::run_steps,
    strangers::Stranger,
    view::{WorldCamera, under_cursor},
};

/// A body is hit where it is, not where its feet are.
const CHEST: f32 = 18.0;
/// The pointer means a body this close to it, in pixels of the world.
const SNAPS: f32 = 15.0;
const MARK: Color = Color::srgb(1.0, 0.95, 0.78);

#[derive(Resource, Default)]
pub struct Aim {
    /// The tile the pointer means. Without a mouse there is none.
    pub at: Option<Vec2>,
    /// The place on the floor under it, while something is about to be put down.
    pub over: Option<Vec2>,
}

pub struct MousePlugin;

impl Plugin for MousePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_mark)
            .add_systems(PreUpdate, point.after(InputSystems).after(read_pointer))
            .add_systems(Update, mark.after(run_steps));
    }
}

fn point(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Transform, With<WorldCamera>>,
    pointer: Res<Pointer>,
    screen: Res<State<Screen>>,
    menu: Res<Menu>,
    own: Res<Own>,
    strangers: Query<(&Stranger, &Pos)>,
    mut aim: ResMut<Aim>,
) {
    let is_free = *screen.get() == Screen::Playing && !menu.is_open() && !pointer.is_taken();
    let at = window
        .physical_cursor_position()
        .filter(|_| is_free)
        .map(|at| under_cursor(at, &window, &camera));
    let Some(at) = at else {
        *aim = Aim::default();
        return;
    };
    let is_high = own.player.aboard || own.player.leap.is_some();
    // Aboard the other train the floor is as high as at home.
    let floor = if is_high || own.on_deck { FLOOR } else { 0.0 };
    let body = strangers
        .iter()
        .filter(|(other, _)| other.can_be_hurt())
        .map(|(_, there)| {
            (
                there.tile,
                project(there.tile, there.height + CHEST).distance(at),
            )
        })
        .filter(|(_, away)| *away < SNAPS)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let on_floor = unproject(at, floor);
    aim.at = Some(body.map_or(unproject(at, floor + CHEST * 0.5), |(tile, _)| tile));
    aim.over = own.player.placing.is_some().then_some(on_floor);
}

/// The light line around the thing that would be used.
#[derive(Component)]
struct Mark;

fn spawn_mark(mut commands: Commands, window: Single<Entity, With<PrimaryWindow>>) {
    let cross = CursorIcon::System(SystemCursorIcon::Crosshair);
    commands.entity(*window).insert(cross);
    commands.spawn((
        Mark,
        Sprite::default(),
        Pos::default(),
        Layer::TrainFront,
        Visibility::Hidden,
    ));
}

fn mark(
    own: Res<Own>,
    screen: Res<State<Screen>>,
    menu: Res<Menu>,
    feeding: Res<Feeding>,
    mut images: ResMut<Assets<Image>>,
    mut outlines: Local<HashMap<AssetId<Image>, Handle<Image>>>,
    items: Query<(Entity, &Pos), (With<Item>, Without<Mark>)>,
    marked: Query<(&Sprite, &Anchor, &Transform, &Pos), Without<Mark>>,
    mark: Single<
        (
            &mut Sprite,
            &mut Anchor,
            &mut Transform,
            &mut Pos,
            &mut Visibility,
            Option<&mut Mesh2d>,
        ),
        With<Mark>,
    >,
) {
    let (mut sprite, mut anchor, mut transform, mut pos, mut visibility, mut mesh) =
        mark.into_inner();
    let fed = feeding.mouth.and_then(|(_, at)| {
        items
            .iter()
            .find(|(_, there)| there.tile.distance(at) < 0.2)
            .map(|(entity, _)| entity)
    });
    let is_shown = *screen.get() == Screen::Playing && !menu.is_open();
    let Some((source, source_anchor, place, source_pos)) = fed
        .or(own.target.entity)
        .filter(|_| is_shown)
        .and_then(|entity| marked.get(entity).ok())
        // Something half finished has no outline of its own.
        .filter(|(source, ..)| source.rect.is_none() && source.color.alpha() > 0.0)
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let id = source.image.id();
    if !outlines.contains_key(&id)
        && let Some(outline) = images.get(id).map(raster::outline_of)
    {
        outlines.insert(id, images.add(outline));
    }
    let Some(outline) = outlines.get(&id) else {
        return;
    };
    if sprite.image != *outline || sprite.flip_x != source.flip_x {
        *sprite = Sprite {
            image: outline.clone(),
            color: MARK,
            alpha_mode: SOLID,
            ..source.clone()
        };
    }
    *anchor = *source_anchor;
    *pos = *source_pos;
    let target = place.translation + Vec3::Z * 0.01;
    set_place(&mut transform, mesh.as_mut(), target);
    visibility.set_if_neq(Visibility::Inherited);
}
