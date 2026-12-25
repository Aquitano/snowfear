//! Where the pointer is in the world. The player looks there, and everything that is thrown, hit or
//! shot goes there.

use std::collections::HashMap;

use bevy::{
    ecs::query::Allow,
    input::InputSystems,
    prelude::*,
    sprite::Anchor,
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon},
};

use crate::{
    art::{SOLID, models::FLOOR, raster},
    controls::Controls,
    ground::{Ground, Side},
    hud::pointer::read_pointer,
    interact::Action,
    intro::Opening,
    iso::{Layer, Pos, by_place, project, set_place, unproject},
    loot::Rich,
    menu::Menu,
    own::Own,
    player::Player,
    run::{Run, Screen},
    steps::run_steps,
    strangers::Stranger,
    turns::Away,
    view::{WorldCamera, under_cursor},
};

/// A body is hit where it is, not where its feet are.
const CHEST: f32 = 18.0;
/// The pointer means a body this close to it, in pixels of the world for each tile of its girth.
const SNAPS: f32 = 27.0;
const MARK: Color = Color::srgb(1.0, 0.95, 0.78);
/// The stove before the first coal, when its line comes and goes.
const CALLS: Color = Color::srgb(1.9, 1.0, 0.35);

/// Where the pointer is in the picture of the world, in parts of a pixel. It goes to the other
/// computer like this, so both reckon with the same place.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Cursor(pub Option<[i16; 2]>);

const PARTS: f32 = 8.0;

impl Cursor {
    pub fn at(at: Vec2) -> Self {
        // Numbers that are too large end at the largest one.
        Self(Some(
            (at * PARTS).round().to_array().map(|part| part as i16),
        ))
    }

    fn place(self) -> Option<Vec2> {
        let parts = self.0?.map(f32::from);
        Some(Vec2::from(parts) / PARTS)
    }
}

#[derive(Resource, Default)]
pub struct Aim {
    /// The tile the pointer means. Without a mouse there is none.
    pub at: Option<Vec2>,
    /// The place on the floor under it, while something is about to be put down.
    pub over: Option<Vec2>,
    /// What can be used and is drawn there, the best first.
    pub on: Vec<Entity>,
    /// Comes from a pointer, and goes with it.
    pub is_pointed: bool,
}

pub struct MousePlugin;

impl Plugin for MousePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_mark)
            .add_systems(
                PreUpdate,
                read_cursor.after(InputSystems).after(read_pointer),
            )
            .add_systems(Update, mark.after(run_steps));
    }
}

fn read_cursor(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Transform, With<WorldCamera>>,
    mut cursor: ResMut<Cursor>,
) {
    let at = window.physical_cursor_position();
    *cursor = at.map_or(Cursor(None), |at| {
        Cursor::at(under_cursor(at, &window, &camera))
    });
}

/// Finds out what the pointer means.
pub fn point(
    controls: Res<Controls>,
    ground: Res<Ground>,
    menu: Res<Menu>,
    player: Single<&Player>,
    strangers: Query<(&Stranger, &Pos)>,
    things: Query<
        (Entity, &Sprite, &Anchor, &Transform, &Pos, Option<&Action>),
        (Or<(With<Action>, With<Rich>)>, Allow<Away>),
    >,
    images: Option<Res<Assets<Image>>>,
    mut aim: ResMut<Aim>,
) {
    let at = controls.cursor.place().filter(|_| !menu.is_open());
    let Some(at) = at else {
        if aim.is_pointed {
            *aim = Aim::default();
        }
        return;
    };
    let is_high = player.aboard || player.leap.is_some();
    // Aboard the other train the floor is as high as at home.
    let is_high = is_high || ground.side(player.aboard) == Side::Deck;
    let floor = if is_high { FLOOR } else { 0.0 };
    let body = strangers
        .iter()
        .filter(|(other, _)| other.can_be_hurt())
        .map(|(other, there)| {
            let middle = project(there.tile, there.height + other.chest());
            (there, middle.distance(at) / other.girth())
        })
        .filter(|(_, away)| *away < SNAPS)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(by_place(a.0, b.0)));
    let on_floor = unproject(at, floor);
    aim.at = Some(body.map_or(unproject(at, floor + CHEST * 0.5), |(there, _)| there.tile));
    aim.over = player.placing.is_some().then_some(on_floor);
    aim.is_pointed = true;
    let mut on: Vec<(bool, f32, &Pos, Entity)> = things
        .iter()
        .filter_map(|(entity, sprite, anchor, place, pos, action)| {
            // The hole in the wall counts as well as what beats in front of it.
            let is_whole = action == Some(&Action::Window);
            let image = images.as_ref()?.get(&sprite.image)?;
            let is_exact = hit(image, sprite, *anchor, place, at, is_whole)?;
            Some((is_exact, place.translation.z, pos, entity))
        })
        .collect();
    on.sort_by(|a, b| {
        let by_picture = b.0.cmp(&a.0).then(b.1.total_cmp(&a.1));
        by_picture.then(by_place(a.2, b.2))
    });
    aim.on = on.into_iter().map(|(.., entity)| entity).collect();
}

/// Whether a place is on what a picture shows, or at least right beside it. Small things are hard to
/// meet otherwise.
fn hit(
    image: &Image,
    sprite: &Sprite,
    anchor: Anchor,
    place: &Transform,
    at: Vec2,
    is_whole: bool,
) -> Option<bool> {
    const BESIDE: f32 = 3.0;
    let size = image.size().as_vec2();
    let from_middle = at - (place.translation.truncate() - anchor.as_vec() * size);
    if (from_middle.abs() - size / 2.0).max_element() > BESIDE {
        return None;
    }
    if is_whole {
        return Some(true);
    }
    let across = if sprite.flip_x { -1.0 } else { 1.0 };
    let pixel = Vec2::new(from_middle.x * across, -from_middle.y) + size / 2.0;
    let is_solid = |at: Vec2| raster::is_solid(image, at.floor().as_ivec2());
    let is_beside = || {
        (0..8).any(|eighth| {
            let around = Vec2::from_angle(eighth as f32 * std::f32::consts::FRAC_PI_4);
            is_solid(pixel + around * BESIDE)
        })
    };
    match is_solid(pixel) {
        true => Some(true),
        false => is_beside().then_some(false),
    }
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
    time: Res<Time<Real>>,
    own: Res<Own>,
    run: Res<Run>,
    opening: Res<Opening>,
    screen: Res<State<Screen>>,
    menu: Res<Menu>,
    actions: Query<(Entity, &Action)>,
    mut images: ResMut<Assets<Image>>,
    mut outlines: Local<HashMap<AssetId<Image>, Handle<Image>>>,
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
    let is_shown = *screen.get() == Screen::Playing && !menu.is_open();
    let calls = run.awaits_first_coal() && !opening.is_on();
    let stove = || {
        let mut stoves = actions
            .iter()
            .filter(|(_, action)| **action == Action::Stove);
        stoves.next().map(|(entity, _)| entity)
    };
    let Some((source, source_anchor, place, source_pos)) = own
        .target
        .entity
        .or_else(|| stove().filter(|_| calls))
        // A blueprint glows by itself.
        .filter(|_| is_shown && own.target.action != Some(Action::Plan))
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
    let glows = 0.5 + 0.5 * (time.elapsed_secs() * 3.5).sin();
    let color = if calls { MARK.mix(&CALLS, glows) } else { MARK };
    if sprite.color != color {
        sprite.color = color;
    }
    *anchor = *source_anchor;
    *pos = *source_pos;
    let target = place.translation + Vec3::Z * 0.01;
    set_place(&mut transform, mesh.as_mut(), target);
    visibility.set_if_neq(Visibility::Inherited);
}
