//! Where the pointer is in the world. The player looks there, and everything that is thrown, hit or
//! shot goes there.

use std::collections::HashMap;

use bevy::{
    ecs::query::Allow,
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    sprite::Anchor,
    window::{CursorIcon, CustomCursor, CustomCursorImage, PrimaryWindow},
};

use crate::{
    art::{SOLID, models::FLOOR, raster},
    controls::Controls,
    ground::{Ground, Side},
    hud::pointer::read_pointer,
    iced::{self, Iced},
    interact::Action,
    intro::Opening,
    iso::{Layer, Pos, by_place, project, set_place, unproject},
    loot::Rich,
    menu::Menu,
    outline::TOO_FAR,
    own::Own,
    player::Player,
    room::Item,
    run::{Run, Screen},
    settings::Settings,
    steps::run_steps,
    strangers::Stranger,
    turns::Away,
    view::{WorldCamera, under_cursor},
};

/// A body is hit where it is, not where its feet are.
pub const CHEST: f32 = 18.0;
/// The pointer means a body this close to it, in pixels of the world for each tile of its girth.
const SNAPS: f32 = 27.0;
const MARK: Color = Color::srgb(1.0, 0.95, 0.78);
/// What gives something when it is hit gets its line from so far away, in tiles.
pub const SHOWS_WITHIN: f32 = 9.0;
/// The stove before the first coal, when its line comes and goes.
const CALLS: Color = Color::srgb(1.9, 1.0, 0.35);
/// The line around a copy, while it slips.
const SLIPS: Color = Color::srgb(0.45, 0.95, 1.25);
/// How close somebody has to be to see that, in tiles, and the seconds of looking until the first time,
/// from one time to the next, and for which it lasts.
const SLIPS_WITHIN: f32 = 2.0;
const SLIPS_AFTER: f32 = 0.9;
const SLIPS_EVERY: f32 = 2.8;
const SLIPS_FOR: f32 = 0.24;

/// Where the pointer is in the picture of the world, in parts of a pixel. It goes to the other
/// computer like this, so both reckon with the same place.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Cursor(pub Option<[i16; 2]>);

/// The thing with the light line around it.
#[derive(Resource, Default)]
pub struct Marked(pub Option<Entity>);

#[derive(Resource)]
struct Crosshairs {
    small: CursorIcon,
    large: CursorIcon,
}

const PARTS: f32 = 8.0;

impl Cursor {
    pub fn at(at: Vec2) -> Self {
        // Numbers that are too large end at the largest one.
        Self(Some(
            (at * PARTS).round().to_array().map(|part| part as i16),
        ))
    }

    pub fn place(self) -> Option<Vec2> {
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
    /// The body it means. Only for the picture.
    pub body: Option<Entity>,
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
            .add_systems(Update, (resize_cursor, mark.after(run_steps)));
    }
}

pub fn read_cursor(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Transform, With<WorldCamera>>,
    mut cursor: ResMut<Cursor>,
) {
    let at = window.physical_cursor_position();
    *cursor = at.map_or(Cursor(None), |at| {
        Cursor::at(under_cursor(at, &window, &camera))
    });
}

/// What can be used, or taken apart.
pub type Things<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Sprite,
        &'static Anchor,
        &'static Transform,
        &'static Pos,
        Option<&'static Action>,
    ),
    (Or<(With<Action>, With<Rich>)>, Allow<Away>),
>;

/// How close the pointer is to a body, if it means it from there.
pub fn means(at: Vec2, other: &Stranger, there: &Pos) -> Option<f32> {
    let middle = project(there.tile, there.height + other.chest());
    let away = middle.distance(at) / other.girth();
    (other.can_be_hurt() && away < SNAPS).then_some(away)
}

/// Finds out what the pointer means.
pub fn point(
    controls: Res<Controls>,
    ground: Res<Ground>,
    menu: Res<Menu>,
    player: Single<(&Player, &Pos)>,
    strangers: Query<(Entity, &Stranger, &Pos)>,
    frozen: Query<&Pos, With<Iced>>,
    things: Things,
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
    let (player, pos) = *player;
    let is_high = player.aboard || player.leap.is_some();
    // Aboard the other train the floor is as high as at home.
    let is_high = is_high || ground.side(player.aboard) == Side::Deck;
    let floor = if is_high { FLOOR } else { 0.0 };
    let body = strangers
        .iter()
        .filter_map(|(entity, other, there)| Some((there, means(at, other, there)?, entity)))
        .filter(|(there, ..)| ground.is_clear(pos.tile, there.tile))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(by_place(a.0, b.0)));
    let on_floor = unproject(at, floor);
    // Whoever is alive comes first.
    let frozen = frozen
        .iter()
        .filter_map(|there| Some((there, iced::means(at, there)?)))
        .filter(|(there, _)| ground.is_clear(pos.tile, there.tile))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(by_place(a.0, b.0)));
    let meant = body
        .map(|(there, ..)| there)
        .or(frozen.map(|(there, _)| there));
    aim.at = Some(meant.map_or(unproject(at, floor + CHEST * 0.5), |there| there.tile));
    aim.body = body.map(|(.., entity)| entity);
    aim.over = player.placing.is_some().then_some(on_floor);
    aim.is_pointed = true;
    aim.on = match &images {
        Some(images) => what_is_at(images, &things, at),
        None => Vec::new(),
    };
}

/// Everything that can be used and whose picture is at this place, the best first.
pub fn what_is_at(images: &Assets<Image>, things: &Things, at: Vec2) -> Vec<Entity> {
    let mut on: Vec<(bool, f32, &Pos, Option<usize>, Entity)> = things
        .iter()
        .filter_map(|(entity, sprite, anchor, place, pos, action)| {
            // The hole in the wall counts as well as what beats in front of it.
            let is_whole = action == Some(&Action::Window);
            let image = images.get(&sprite.image)?;
            let is_exact = hit(image, sprite, *anchor, place, at, is_whole)?;
            let seat = action.and_then(|action| action.seat());
            Some((is_exact, place.translation.z, pos, seat, entity))
        })
        .collect();
    on.sort_by(|a, b| {
        let by_picture = b.0.cmp(&a.0).then(b.1.total_cmp(&a.1));
        by_picture.then(by_place(a.2, b.2)).then(a.3.cmp(&b.3))
    });
    on.into_iter().map(|(.., entity)| entity).collect()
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

fn spawn_mark(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    window: Single<Entity, With<PrimaryWindow>>,
) {
    let cursors = Crosshairs {
        small: crosshair(&mut images, 32),
        large: crosshair(&mut images, 64),
    };
    commands.entity(*window).insert(cursors.small.clone());
    commands.insert_resource(cursors);
    commands.spawn((
        Mark,
        Sprite::default(),
        Pos::default(),
        Layer::TrainFront,
        Visibility::Hidden,
    ));
}

// A light line with a dark rim stays visible over both snow and the unlit cars.
fn crosshair(images: &mut Assets<Image>, size: u32) -> CursorIcon {
    let center = size / 2;
    let scale = size / 32;
    let mut pixels = vec![0; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let dx = x.abs_diff(center);
            let dy = y.abs_diff(center);
            let across = dx.min(dy);
            let along = dx.max(dy);
            if !(3 * scale..center).contains(&along) || across > scale + 1 {
                continue;
            }
            let rim = across >= scale || along == 3 * scale || along == center - 1;
            let color = if rim {
                [12, 14, 19, 255]
            } else {
                [245, 239, 215, 255]
            };
            let pixel = ((y * size + x) * 4) as usize;
            pixels[pixel..pixel + 4].copy_from_slice(&color);
        }
    }
    CursorIcon::Custom(CustomCursor::Image(CustomCursorImage {
        handle: images.add(raster::image(size, size, pixels)),
        hotspot: (center as u16, center as u16),
        ..default()
    }))
}

fn resize_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    mut letters: MessageReader<KeyboardInput>,
    cursors: Res<Crosshairs>,
    mut settings: ResMut<Settings>,
    mut cursor: Single<&mut CursorIcon, With<PrimaryWindow>>,
) {
    let mut wanted = if keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) {
        Some(true)
    } else if keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]) {
        Some(false)
    } else {
        None
    };
    // The printed signs move between layouts. Leave the weapon keys to their weapons.
    for event in letters.read() {
        if !event.state.is_pressed()
            || event.repeat
            || matches!(
                event.key_code,
                KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3
            )
        {
            continue;
        }
        if let Key::Character(sign) = &event.logical_key {
            match sign.as_str() {
                "+" => wanted = Some(true),
                "-" => wanted = Some(false),
                _ => {}
            }
        }
    }
    if let Some(is_large) = wanted.filter(|it| *it != settings.has_large_cursor) {
        settings.change(|it| it.has_large_cursor = is_large);
    }
    let wanted = match settings.has_large_cursor {
        true => &cursors.large,
        false => &cursors.small,
    };
    if **cursor != *wanted {
        **cursor = wanted.clone();
    }
}

/// Whether the line does not lie on a copy right now, for somebody who has looked at it for so long.
fn slips(looked_for: f32) -> bool {
    looked_for >= SLIPS_AFTER && (looked_for - SLIPS_AFTER) % SLIPS_EVERY < SLIPS_FOR
}

fn keep_looking(
    looked_for: &mut f32,
    looked_at: &mut Option<Entity>,
    target: Option<Entity>,
    dt: f32,
) {
    let same_target = *looked_at == target;
    *looked_at = target;
    *looked_for = if same_target && target.is_some() {
        *looked_for + dt
    } else {
        0.0
    };
}

fn mark(
    time: Res<Time<Real>>,
    own: Res<Own>,
    run: Res<Run>,
    opening: Res<Opening>,
    screen: Res<State<Screen>>,
    menu: Res<Menu>,
    actions: Query<(Entity, &Action)>,
    items: Query<&Item>,
    (aim, rich): (Res<Aim>, Query<&Pos, (With<Rich>, Without<Mark>)>),
    mut images: ResMut<Assets<Image>>,
    mut outlines: Local<HashMap<AssetId<Image>, Handle<Image>>>,
    mut looked_for: Local<f32>,
    mut looked_at: Local<Option<Entity>>,
    mut what: ResMut<Marked>,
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
    // Only the line moves and never the copy itself. The rules ask where a thing is drawn, and this is
    // seen on one computer only.
    let is_looking = own.target.is_pointed_at && own.target.at.distance(own.tile) < SLIPS_WITHIN;
    let copy = own
        .target
        .entity
        .filter(|entity| items.get(*entity).is_ok_and(|item| item.fake));
    let target = copy.filter(|_| is_looking && is_shown);
    keep_looking(&mut looked_for, &mut looked_at, target, time.delta_secs());
    let slips = slips(*looked_for);
    let calls = run.awaits_first_coal() && !opening.is_on();
    let stove = || {
        let mut stoves = actions
            .iter()
            .filter(|(_, action)| **action == Action::Stove);
        stoves.next().map(|(entity, _)| entity)
    };
    // What one can break shows that before one is close enough for a blow.
    let far = (aim.on.iter().copied()).find(|entity| {
        rich.get(*entity)
            .is_ok_and(|at| at.tile.distance(own.tile) < SHOWS_WITHIN)
    });
    let is_far = own.target.entity.is_none() && far.is_some();
    let target = own
        .target
        .entity
        .or(far)
        .or_else(|| stove().filter(|_| calls))
        // A blueprint glows by itself.
        .filter(|_| is_shown && own.target.action != Some(Action::Plan));
    what.0 = target.filter(|_| !slips);
    let Some((source, source_anchor, place, source_pos)) = target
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
    let color = match (calls, slips) {
        _ if is_far => TOO_FAR,
        (true, _) => MARK.mix(&CALLS, glows),
        (_, true) => SLIPS,
        _ => MARK,
    };
    if sprite.color != color {
        sprite.color = color;
    }
    *anchor = *source_anchor;
    *pos = *source_pos;
    let aside = if slips {
        Vec3::new(2.0, 1.0, 0.0)
    } else {
        Vec3::ZERO
    };
    let target = place.translation + aside + Vec3::Z * 0.01;
    set_place(&mut transform, mesh.as_mut(), target);
    visibility.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::{interact::Target, legacy::Legacy, train::Kind};

    /// In how many of the frames of ten seconds the line does not lie on a thing at which somebody looks.
    fn slips_seen(fake: bool, from: f32, is_pointed_at: bool) -> usize {
        const FRAMES: usize = 600;
        let mut app = App::new();
        let frame = Duration::from_secs_f32(10.0 / FRAMES as f32);
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
            .insert_resource(Run::new(1, Legacy::default()))
            .insert_resource(State::new(Screen::Playing))
            .init_resource::<Opening>()
            .init_resource::<Menu>()
            .init_resource::<Aim>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Marked>()
            .add_systems(Update, mark);
        let picture = raster::image(1, 1, vec![255; 4]);
        let image = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
        let id = 7;
        let kind = Kind::Chair;
        let at = Pos::new(2.5, 4.5, FLOOR);
        let place = Transform::from_xyz(40.0, 30.0, 200.0);
        let thing = (
            Item { id, kind, fake },
            Sprite::from_image(image),
            at,
            place,
        );
        let entity = Some(app.world_mut().spawn(thing).id());
        let line = (Mark, Sprite::default(), at, Visibility::Hidden);
        let line = app.world_mut().spawn(line).id();
        app.insert_resource(Own {
            tile: at.tile + Vec2::X * from,
            target: Target {
                entity,
                at: at.tile,
                is_pointed_at,
                ..default()
            },
            ..default()
        });
        let mut slips = 0;
        for _ in 0..FRAMES {
            app.update();
            let line = app.world().get::<Transform>(line).unwrap().translation;
            slips += usize::from(line.xy() != place.translation.xy());
        }
        slips
    }

    #[test]
    fn only_the_line_around_a_copy_slips_and_only_from_close_by() {
        let seen = slips_seen(true, 1.2, true);
        assert!((10..100).contains(&seen), "{seen} of 600");
        assert_eq!(slips_seen(false, 1.2, true), 0, "one's own thing");
        assert_eq!(slips_seen(true, 2.5, true), 0, "from farther away");
        assert_eq!(slips_seen(true, 1.2, false), 0, "only stands beside it");
    }

    #[test]
    fn changing_copies_starts_the_look_timer_again() {
        let first = Entity::PLACEHOLDER;
        let second = Entity::from_bits(2);
        let mut looked_for = 0.0;
        let mut looked_at = None;
        keep_looking(&mut looked_for, &mut looked_at, Some(first), 0.8);
        assert!(!slips(looked_for));
        keep_looking(&mut looked_for, &mut looked_at, Some(second), 0.2);
        assert!(!slips(looked_for));
        keep_looking(&mut looked_for, &mut looked_at, Some(second), 1.0);
        assert!(slips(looked_for));
    }
}
