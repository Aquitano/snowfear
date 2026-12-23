//! The mouse in the world. It points things out, walks there and then presses the keys, so a click
//! does what its key does and nothing else. It only works alone, because the computer of another player
//! hears of the keys and not of what the mouse means.

use std::collections::HashMap;

use bevy::{input::InputSystems, prelude::*, sprite::Anchor, window::PrimaryWindow};

use crate::{
    art::{SOLID, models::FLOOR, raster},
    controls::Hands,
    ground::Ground,
    hud::pointer::{DOUBLE_CLICK, Pointer, read_pointer},
    interact::{Action, Target, is_on_offer, prompts, reaches},
    iso::{Layer, Pos, set_place, unproject},
    journey::Blackout,
    own::Own,
    player::{Dropped, Player, swing_reaches},
    run::{Run, Screen},
    steps::run_steps,
    strangers::Stranger,
    view::{WorldCamera, under_cursor, zoom},
};

/// A pointer this close to a picture still means it, in pixels of the canvas.
const SLACK: i32 = 4;
/// A thing the pointer rests on for this long stays picked while the pointer is on its way to the
/// keys at the bottom of the screen.
const RESTS_FOR: f32 = 0.25;
/// Closer than this to the pointer the player has arrived, in tiles.
const ARRIVED: f32 = 0.3;
const MARK: Vec3 = Vec3::new(1.0, 0.95, 0.78);
const FAR_MARK: f32 = 0.65;
const WALKING: [KeyCode; 8] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::ArrowUp,
    KeyCode::ArrowLeft,
    KeyCode::ArrowDown,
    KeyCode::ArrowRight,
];

pub struct MousePlugin;

impl Plugin for MousePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_mark)
            .add_systems(PreUpdate, point.after(InputSystems).after(read_pointer))
            .add_systems(Update, mark.after(run_steps));
    }
}

#[derive(Resource, Default)]
pub struct Mouse {
    /// The thing the mouse means. Without one, the target is what the player faces.
    pub pick: Option<Entity>,
    /// The same thing while it is out of reach. It gets an outline and no keys.
    pub far: Option<Entity>,
    /// Where to walk while no key says otherwise, as a direction on the ground.
    pub heading: Option<Vec2>,
    /// The player keeps facing this way during a swing, even while walking another way.
    pub faces: Option<Vec2>,
    /// The place on the floor under it, while somebody puts something down.
    pub over: Option<Vec2>,
    /// The mouse was used after the last walking key.
    leads: bool,
    cursor: Option<Vec2>,
    /// The camera follows the player to the clicked thing and slides others under the pointer.
    /// Until the pointer leaves this place it still means the clicked one.
    clicked_at: Option<Vec2>,
    /// Seconds in which another click at the same place is the second half of a double click.
    just_used: f32,
    hovered: Option<Entity>,
    rested: f32,
    /// Somebody to hit, in reach.
    foe: Option<Entity>,
    chosen: Option<Entity>,
    order: Option<Order>,
    key_down: Option<KeyDown>,
}

#[derive(Clone, Copy)]
enum Order {
    /// Towards the pointer, for as long as the button is down.
    Walk,
    Use(Entity),
}

struct KeyDown {
    key: KeyCode,
    /// Stays down as long as the button does and this is the target.
    held_on: Option<Entity>,
}

impl Mouse {
    fn press(&mut self, keys: &mut ButtonInput<KeyCode>, key: KeyCode, held_on: Option<Entity>) {
        self.release(keys);
        keys.press(key);
        self.key_down = Some(KeyDown { key, held_on });
    }

    fn release(&mut self, keys: &mut ButtonInput<KeyCode>) {
        if let Some(down) = self.key_down.take() {
            keys.release(down.key);
        }
    }

    fn face(&mut self, player: &mut Player, direction: Vec2) {
        if player.swing == 0.0 {
            player.facing = direction;
            self.faces = Some(direction);
        }
    }
}

fn point(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Transform, With<WorldCamera>>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    (screen, own, blackout): (Res<State<Screen>>, Res<Own>, Res<Blackout>),
    (run, ground, hands): (Res<Run>, Res<Ground>, Res<Hands>),
    (images, atlases): (Res<Assets<Image>>, Res<Assets<TextureAtlasLayout>>),
    player: Option<Single<(&mut Player, &Pos)>>,
    pictures: Query<(&Sprite, &Anchor, &Transform, &InheritedVisibility)>,
    things: Query<(Entity, &Action, &Pos), With<Sprite>>,
    strangers: Query<(Entity, &Stranger, &Pos), Without<Action>>,
    dropped: Query<&Dropped>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<Mouse>,
) {
    let mouse = &mut *mouse;
    let target = &own.target;
    // On a fast screen some pictures come without a step, and the rules have not answered yet.
    let has_stepped = hands.is_changed();
    if let Some(down) = &mouse.key_down {
        let goes_on = buttons.pressed(MouseButton::Left)
            && down
                .held_on
                .is_some_and(|on| !has_stepped || target.entity == Some(on) && things.contains(on));
        if !goes_on {
            mouse.release(&mut keys);
        }
    }
    let cursor = window.physical_cursor_position();
    if cursor != mouse.cursor || buttons.get_just_pressed().len() > 0 {
        mouse.leads = true;
    }
    mouse.cursor = cursor;

    let is_busy = *screen.get() != Screen::Playing
        || run.is_together()
        || own.menu.is_open()
        || blackout.is_running();
    let Some(player) = player.filter(|_| !is_busy) else {
        *mouse = Mouse {
            leads: mouse.leads,
            cursor,
            key_down: mouse.key_down.take(),
            ..default()
        };
        return;
    };
    let (mut player, from) = player.into_inner();
    let (aboard, facing, from) = (player.aboard, player.facing, from.tile);
    if keys.any_pressed(WALKING) || player.dazed > 0.0 {
        mouse.order = None;
    }
    if keys.any_just_pressed(WALKING) {
        mouse.leads = false;
        mouse.chosen = None;
    }
    if has_stepped && player.swing == 0.0 {
        mouse.faces = None;
    }

    if player.placing.is_some() {
        let at = cursor
            .filter(|_| mouse.leads && !pointer.is_taken())
            .map(|at| unproject(under_cursor(at, &window, &camera), FLOOR));
        let down = mouse.key_down.take();
        *mouse = Mouse {
            leads: mouse.leads,
            cursor,
            over: at,
            key_down: down,
            ..default()
        };
        if at.is_some() && buttons.just_pressed(MouseButton::Left) {
            mouse.press(&mut keys, KeyCode::KeyE, None);
        } else if at.is_some() && buttons.just_pressed(MouseButton::Right) {
            mouse.press(&mut keys, KeyCode::KeyR, None);
        }
        return;
    }
    mouse.over = None;

    let in_danger = strangers.iter().any(|(_, other, _)| other.aboard == aboard);
    let is_offered =
        |action: Action, at: &Pos| is_on_offer(action, at.tile, aboard, &run, aboard && in_danger);
    let place_of = |entity: Entity| {
        let thing = things.get(entity).map(|(.., at)| at.tile);
        thing.or(strangers.get(entity).map(|(.., at)| at.tile)).ok()
    };
    let towards = |at: Vec2| (at - from).try_normalize().unwrap_or(facing);
    let is_in_reach = |entity: Entity| {
        things.get(entity).is_ok_and(|(_, action, at)| {
            is_offered(*action, at) && reaches(*action, from, towards(at.tile), at.tile)
        })
    };

    let under_pointer = cursor.map(|at| under_cursor(at, &window, &camera));
    let on_ground = |at: Vec2| unproject(at, if aboard { FLOOR } else { 0.0 });
    let in_world = under_pointer.filter(|_| !pointer.is_taken());
    let bound_for = |order: Option<Order>| match order {
        Some(Order::Use(thing)) => Some(thing),
        _ => None,
    };
    let stays_within = SLACK as f32 * zoom(window.physical_size());
    mouse.clicked_at = mouse
        .clicked_at
        .filter(|then| cursor.is_some_and(|now| now.distance(*then) < stays_within));
    let clicked = mouse
        .clicked_at
        .and(bound_for(mouse.order).or(mouse.chosen))
        .filter(|thing| in_world.is_some() && things.contains(*thing));
    let under = |at: Vec2| {
        let things = things
            .iter()
            .filter(|(_, action, at)| is_offered(**action, at))
            .map(|(entity, ..)| entity);
        let strangers = strangers
            .iter()
            .filter(|(_, other, _)| other.aboard == aboard)
            .map(|(entity, ..)| entity);
        things
            .chain(strangers)
            .filter_map(|entity| {
                let (sprite, anchor, place, visible) = pictures.get(entity).ok()?;
                let image = images.get(&sprite.image).filter(|_| visible.get())?;
                let local = at - place.translation.truncate();
                let (Ok(texel) | Err(texel)) =
                    sprite.compute_pixel_space_point(local, *anchor, &images, &atlases);
                let miss = distance_to_picture(image, texel.floor().as_ivec2())?;
                Some((entity, miss, place.translation.z))
            })
            .min_by(|(_, a, a_depth), (_, b, b_depth)| {
                a.total_cmp(b).then(b_depth.total_cmp(a_depth))
            })
            .map(|(entity, ..)| entity)
    };
    let found = in_world.and_then(under);
    let is_somebody = found.is_some_and(|found| strangers.contains(found));
    let hovered = clicked.filter(|_| !is_somebody).or(found);
    mouse.rested = if hovered == mouse.hovered {
        mouse.rested + time.delta_secs()
    } else {
        0.0
    };
    mouse.hovered = hovered;
    if mouse.leads && mouse.rested > RESTS_FOR && hovered.is_some_and(is_in_reach) {
        mouse.chosen = hovered;
    }
    mouse.chosen = mouse.chosen.filter(|chosen| is_in_reach(*chosen));
    mouse.foe = hovered.filter(|foe| {
        let at = strangers.get(*foe).map(|(.., at)| at.tile);
        at.is_ok_and(|at| swing_reaches(from, towards(at), at))
    });

    let aim = match in_world {
        Some(at) => Some(hovered.and_then(place_of).unwrap_or(on_ground(at))),
        None => mouse.chosen.and_then(place_of),
    };
    let may_hit = !aboard || in_danger;
    mouse.just_used = (mouse.just_used - time.delta_secs()).max(0.0);
    let is_double = mouse.just_used > 0.0 && mouse.clicked_at.is_some();
    if buttons.just_pressed(MouseButton::Left) && in_world.is_some() && !is_double {
        mouse.order = match hovered {
            None => Some(Order::Walk),
            Some(thing) if things.contains(thing) => Some(Order::Use(thing)),
            Some(_) => None,
        };
        mouse.chosen = None;
        mouse.clicked_at = bound_for(mouse.order).and(cursor);
    }
    let hits = buttons.just_pressed(MouseButton::Right) && in_world.is_some() && may_hit
        || buttons.just_pressed(MouseButton::Left) && mouse.foe.is_some();
    // The keys that need a direction take it from the pointer too.
    let aims = may_hit && keys.any_just_pressed([KeyCode::Space, KeyCode::KeyF, KeyCode::KeyR]);
    if let Some(aim) = aim
        && (hits || aims && mouse.leads)
    {
        mouse.face(&mut player, towards(aim));
    }
    if hits {
        mouse.order = None;
        // A blow at something else must not land on what the mouse chose before.
        mouse.chosen = mouse.chosen.filter(|chosen| hovered == Some(*chosen));
        mouse.press(&mut keys, KeyCode::Space, None);
    }

    let held = target.entity.filter(|_| target.held > 0.0);
    let pointed_at = hovered.filter(|thing| things.contains(*thing));
    mouse.pick = held
        .or(pointed_at)
        .or(bound_for(mouse.order))
        .or(mouse.chosen)
        .filter(|_| mouse.leads);
    // Someone who presses a key does not mean a thing out of reach that the mouse happens to be on.
    let uses_key = keys.any_just_pressed([KeyCode::KeyE, KeyCode::KeyF, KeyCode::Space]);
    if uses_key && !aims && !hits && mouse.pick.is_some_and(|pick| !is_in_reach(pick)) {
        mouse.leads = false;
        mouse.order = None;
        mouse.pick = None;
    }

    mouse.heading = None;
    match mouse.order {
        None => {}
        Some(Order::Walk) => {
            let to = under_pointer.map(on_ground);
            if !buttons.pressed(MouseButton::Left) {
                mouse.order = None;
            } else if let Some(to) = to.filter(|to| to.distance(from) > ARRIVED) {
                let way = ground.way(from, to, aboard);
                mouse.heading = Some(way.unwrap_or(to - from).normalize_or_zero());
            }
        }
        Some(Order::Use(thing)) if is_in_reach(thing) => {
            mouse.order = None;
            mouse.just_used = DOUBLE_CLICK;
            mouse.pick = Some(thing);
            mouse.chosen = Some(thing);
            if let Some(at) = place_of(thing) {
                mouse.face(&mut player, towards(at));
            }
            let offers = things.get(thing).map_or(Vec::new(), |(_, action, _)| {
                let loot = dropped.get(thing).ok().map(|dropped| dropped.0);
                prompts(&Target::new(thing, *action, loot), &run, &player, None)
            });
            if let Some(first) = offers.first() {
                let can_hold = offers
                    .iter()
                    .any(|offer| offer.button == first.button && offer.is_held);
                mouse.press(&mut keys, first.button.key(), can_hold.then_some(thing));
            }
        }
        Some(Order::Use(thing)) => {
            let offered = things.get(thing).ok();
            let way = offered
                .filter(|(_, action, at)| is_offered(**action, at))
                .and_then(|(.., at)| ground.way(from, at.tile, aboard));
            match way {
                Some(way) => mouse.heading = Some(way.normalize_or_zero()),
                None => mouse.order = None,
            }
        }
    }
    mouse.far = mouse.pick.filter(|pick| !is_in_reach(*pick));
}

/// From a pixel to the nearest one that is part of the picture, if that is close enough.
fn distance_to_picture(image: &Image, at: IVec2) -> Option<f32> {
    let around = -SLACK..=SLACK;
    around
        .clone()
        .flat_map(|y| around.clone().map(move |x| IVec2::new(x, y)))
        .filter(|step| raster::is_solid(image, at + *step))
        .map(|step| step.length_squared() as f32)
        .min_by(f32::total_cmp)
}

/// The light line around the thing that would be used.
#[derive(Component)]
struct Mark;

fn spawn_mark(mut commands: Commands) {
    commands.spawn((
        Mark,
        Sprite::default(),
        Pos::default(),
        Layer::TrainFront,
        Visibility::Hidden,
    ));
}

fn mark(
    mouse: Res<Mouse>,
    own: Res<Own>,
    screen: Res<State<Screen>>,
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
    let entity = mouse.foe.or(mouse.far).or(own.target.entity);
    let is_shown = *screen.get() == Screen::Playing && !own.menu.is_open();
    let Some((source, source_anchor, place, source_pos)) = entity
        .filter(|_| is_shown)
        .and_then(|entity| marked.get(entity).ok())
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
    let is_far = mouse.foe.is_none() && mouse.far.is_some();
    let [red, green, blue] = (MARK * if is_far { FAR_MARK } else { 1.0 }).to_array();
    let color = Color::srgb(red, green, blue);
    if sprite.image != *outline || sprite.color != color || sprite.flip_x != source.flip_x {
        *sprite = Sprite {
            image: outline.clone(),
            color,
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
