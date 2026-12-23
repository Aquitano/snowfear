use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    cold::Stage,
    effects::{Effects, spray},
    gear::Gear,
    ground::Ground,
    iso::{Layer, Pos, screen_to_tile_direction},
    lamps::Soft,
    menu::Menu,
    mouse::Mouse,
    run::{Loot, Run},
    sound::Cue,
    stops::Smashable,
    strangers::Stranger,
    traces::Treads,
    train::TRAIN_WIDTH,
    view::{Glow, Mood},
};

#[derive(Component)]
pub struct Player {
    pub aboard: bool,
    pub facing: Vec2,
    pub stride: f32,
    /// Counts down through the visible swing, then through the recovery.
    pub swing: f32,
    /// Knocked off balance.
    pub dazed: f32,
}

#[derive(Component)]
pub struct BurningFlare {
    pub left: f32,
}

#[derive(Component)]
pub struct Dropped(pub Loot);

pub const SWING_SECONDS: f32 = 0.55;
const SWING_VISIBLE_UNTIL: f32 = 0.3;
const REACH: f32 = 1.6;
const OWN_LIGHT: f32 = 0.36;
pub const FLARE_SECONDS: f32 = 8.0;

pub fn spawn_player(commands: &mut Commands, art: &Art) {
    commands.spawn((
        crate::InRun,
        Player {
            aboard: true,
            facing: Vec2::Y,
            stride: 0.0,
            swing: 0.0,
            dazed: 0.0,
        },
        Treads::default(),
        Pos::new(2.5, 3.4, FLOOR),
        Layer::Train,
        art.sprite(Look::Survivor {
            direction: 2,
            frame: 0,
            load: 0,
            bar: false,
        }),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.82, 0.58),
            radius: 96.0,
            power: OWN_LIGHT,
            flicker: 0.05,
            lift: 18.0,
            in_train: false,
            halo: None,
        },
    ));
}

/// Aboard, the player's own light only shows once the lamps are out.
pub fn dim_own_light(mood: Res<Mood>, player: Single<(&Player, &mut Glow)>) {
    let (player, mut glow) = player.into_inner();
    glow.power = OWN_LIGHT * if player.aboard { mood.tunnel } else { 1.0 };
}

pub fn walk(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    ground: Res<Ground>,
    run: Res<Run>,
    menu: Res<Menu>,
    mouse: Res<Mouse>,
    player: Single<(&mut Player, &mut Pos)>,
) {
    let (mut player, mut pos) = player.into_inner();
    let dt = time.delta_secs().min(0.05);
    player.swing = (player.swing - dt).max(0.0);
    player.dazed = (player.dazed - dt).max(0.0);

    let pressed = |options: [KeyCode; 2]| keys.any_pressed(options) as i32 as f32;
    let input = Vec2::new(
        pressed([KeyCode::KeyD, KeyCode::ArrowRight])
            - pressed([KeyCode::KeyA, KeyCode::ArrowLeft]),
        pressed([KeyCode::KeyW, KeyCode::ArrowUp]) - pressed([KeyCode::KeyS, KeyCode::ArrowDown]),
    );
    let by_keys = screen_to_tile_direction(input);
    let direction = if by_keys == Vec2::ZERO {
        mouse.heading.unwrap_or_default()
    } else {
        by_keys
    };
    if direction == Vec2::ZERO || menu.is_open() || player.dazed > 0.0 {
        player.stride = 0.0;
        return;
    }
    player.facing = mouse.faces.unwrap_or(direction);
    let speed = run.walking_speed()
        * if player.swing > SWING_VISIBLE_UNTIL {
            0.4
        } else {
            1.0
        };
    let before = pos.tile;
    pos.tile = ground.slide(pos.tile, direction * speed * dt, player.aboard);
    let moved = pos.tile.distance(before);
    player.stride = if moved > 0.0 {
        player.stride + moved * 2.6
    } else {
        0.0
    };
}

/// Whether a swing from here hits something there.
pub fn swing_reaches(from: Vec2, facing: Vec2, target: Vec2) -> bool {
    let away = target - from;
    away.length() < REACH && away.normalize_or_zero().dot(facing) > 0.2 || away.length() < 0.6
}

pub fn swing(
    mut commands: Commands,
    art: Res<Art>,
    keys: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<Run>,
    menu: Res<Menu>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<Cue>,
    player: Single<(&mut Player, &Pos), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &mut Pos)>,
    smashables: Query<(Entity, &Pos), (With<Smashable>, Without<Stranger>, Without<Player>)>,
    mut ground: ResMut<Ground>,
) {
    let (mut player, pos) = player.into_inner();
    let danger_aboard = strangers
        .iter()
        .any(|(stranger, _)| stranger.aboard == player.aboard);
    // Aboard, the swing key only works against someone. Breaking your own things takes a long press.
    let may_swing = !player.aboard || danger_aboard;
    if !keys.just_pressed(KeyCode::Space) || !may_swing || menu.is_open() || player.swing > 0.0 {
        return;
    }
    player.swing = SWING_SECONDS;
    cues.write(Cue::Swing);
    let in_reach = |target: Vec2| swing_reaches(pos.tile, player.facing, target);
    for (mut stranger, mut at) in &mut strangers {
        if stranger.aboard == player.aboard && in_reach(at.tile) {
            stranger.take_hit(if run.has_bar { 2 } else { 1 });
            let shove = (at.tile - pos.tile).normalize_or_zero() * 0.9;
            at.tile = ground.slide(at.tile, shove, stranger.aboard);
            spray(
                &mut commands,
                &art,
                *at,
                Layer::NearSide,
                Color::srgb_u8(200, 210, 220),
                10,
            );
            effects.jolt = 2.0;
            cues.write(Cue::Hit);
        }
    }
    if player.aboard {
        return;
    }
    for (entity, at) in &smashables {
        if !in_reach(at.tile) {
            continue;
        }
        commands.entity(entity).despawn();
        ground.outside_blocked.remove(&at.tile.floor().as_ivec2());
        spray(
            &mut commands,
            &art,
            *at,
            Layer::NearSide,
            Color::srgb_u8(156, 106, 67),
            14,
        );
        effects.jolt = 1.5;
        cues.write(Cue::Smash);
        let found = match run.rng.u8(0..10) {
            0..=3 => Some(Loot::Scrap),
            4..=5 => Some(Loot::Coal),
            6 => Some(Loot::Flare),
            _ => None,
        };
        if let Some(loot) = found {
            drop_loot(&mut commands, &art, loot, at.tile);
        }
    }
}

pub fn loot_look(loot: Loot) -> Look {
    match loot {
        Loot::Coal => Look::CoalSack,
        Loot::Scrap => Look::ScrapSack,
        Loot::CarKey => Look::CarKey,
        Loot::Flare => Gear::Flare.look(),
        Loot::FireCan => Gear::FireCan.look(),
        Loot::BellLine => Gear::BellLine.look(),
    }
}

pub fn drop_loot(commands: &mut Commands, art: &Art, loot: Loot, tile: Vec2) {
    commands.spawn((
        crate::InRun,
        crate::stops::AtStop,
        Dropped(loot),
        crate::interact::Action::PickUp,
        Pos::new(tile.x, tile.y, 0.0),
        Layer::NearSide,
        art.sprite(loot_look(loot)),
    ));
}

pub fn use_bag(
    mut commands: Commands,
    art: Res<Art>,
    keys: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<Cue>,
    menu: Res<Menu>,
    player: Single<(&Player, &Pos)>,
) {
    let (player, pos) = player.into_inner();
    if player.aboard || menu.is_open() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyQ)
        && let Some(loot) = run.bag.pop()
    {
        let behind = pos.tile - player.facing * 0.5;
        let beside_the_train = behind.max(Vec2::new(TRAIN_WIDTH + 0.2, f32::MIN));
        cues.write(Cue::Drop);
        drop_loot(&mut commands, &art, loot, beside_the_train);
    }
}

pub fn burn_flares(
    mut commands: Commands,
    time: Res<Time>,
    mut flares: Query<(Entity, &mut BurningFlare)>,
) {
    for (entity, mut flare) in &mut flares {
        flare.left -= time.delta_secs().min(0.05);
        if flare.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn direction_index(facing: Vec2) -> u8 {
    let eighth = facing.to_angle() / std::f32::consts::FRAC_PI_4;
    (eighth.round() as i32).rem_euclid(8) as u8
}

pub fn pose_player(
    art: Res<Art>,
    run: Res<Run>,
    player: Single<(
        &Player,
        &mut Pos,
        &mut Layer,
        &mut Sprite,
        &mut bevy::sprite::Anchor,
    )>,
) {
    let (player, mut pos, mut layer, mut sprite, mut anchor) = player.into_inner();
    pos.height = if player.aboard {
        FLOOR
    } else {
        // Down the step beside the door.
        (FLOOR - (pos.tile.x - TRAIN_WIDTH - 0.4) * 16.0).clamp(0.0, FLOOR)
    };
    layer.set_if_neq(if player.aboard {
        Layer::Train
    } else {
        Layer::NearSide
    });
    let frame = match player.swing {
        left if left > SWING_VISIBLE_UNTIL => 4,
        _ if player.stride > 0.0 => (player.stride as u32 % 4) as u8,
        _ => 0,
    };
    let look = Look::Survivor {
        direction: direction_index(player.facing),
        frame,
        load: run.bag.len().div_ceil(2).min(2) as u8,
        bar: run.has_bar,
    };
    let color = if player.dazed > 0.0 {
        Color::srgb(1.6, 0.8, 0.8)
    } else {
        match Stage::of(run.warmth) {
            Stage::Warm | Stage::Chilled => Color::WHITE,
            Stage::Freezing => Color::srgb(0.86, 0.95, 1.12),
            Stage::Numb => Color::srgb(0.76, 0.9, 1.14),
        }
    };
    art.repaint(look, color, &mut sprite, &mut anchor);
}
