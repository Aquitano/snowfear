use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    effects::{Effects, spray},
    ground::Ground,
    interact::Menu,
    iso::{Layer, Pos, screen_to_tile_direction},
    run::{Loot, Run},
    stops::Smashable,
    strangers::Stranger,
    train::TRAIN_WIDTH,
    view::{Glow, Halo},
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

const SWING_SECONDS: f32 = 0.55;
const SWING_VISIBLE_UNTIL: f32 = 0.3;
const REACH: f32 = 1.6;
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
        Pos::new(2.5, 3.4, FLOOR),
        Layer::Train,
        art.sprite(Look::Survivor {
            direction: 2,
            frame: 0,
            load: 0,
            bar: false,
        }),
        Glow {
            color: Vec3::new(1.0, 0.82, 0.58),
            radius: 96.0,
            power: 0.42,
            flicker: 0.05,
            lift: 18.0,
            in_train: false,
            halo: None,
        },
    ));
}

pub fn walk(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    ground: Res<Ground>,
    run: Res<Run>,
    menu: Res<Menu>,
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
    let direction = screen_to_tile_direction(input);
    if direction == Vec2::ZERO || menu.is_open() || player.dazed > 0.0 {
        player.stride = 0.0;
        return;
    }
    player.facing = direction;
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

pub fn drop_loot(commands: &mut Commands, art: &Art, loot: Loot, tile: Vec2) {
    let look = match loot {
        Loot::Coal => Look::CoalSack,
        Loot::Scrap => Look::ScrapSack,
        Loot::Flare => Look::FlareStick,
        Loot::CarKey => Look::CarKey,
    };
    commands.spawn((
        crate::InRun,
        crate::stops::AtStop,
        Dropped(loot),
        crate::interact::Action::PickUp,
        Pos::new(tile.x, tile.y, 0.0),
        Layer::NearSide,
        art.sprite(look),
    ));
}

pub fn use_bag_and_flares(
    mut commands: Commands,
    art: Res<Art>,
    keys: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<Run>,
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
        drop_loot(&mut commands, &art, loot, beside_the_train);
    }
    if keys.just_pressed(KeyCode::KeyF) && run.flares > 0 {
        run.flares -= 1;
        commands.spawn((
            crate::InRun,
            crate::stops::AtStop,
            BurningFlare {
                left: FLARE_SECONDS,
            },
            Pos {
                tile: pos.tile + player.facing * 0.7,
                height: 0.0,
            },
            Layer::NearSide,
            art.sprite(Look::FlareStick),
            Glow {
                color: Vec3::new(1.0, 0.2, 0.22),
                radius: 170.0,
                power: 1.6,
                flicker: 0.25,
                lift: 6.0,
                in_train: false,
                halo: Some(Halo {
                    radius: 60.0,
                    power: 0.5,
                    lift: 4.0,
                }),
            },
        ));
    }
}

pub fn burn_flares(
    mut commands: Commands,
    time: Res<Time>,
    mut flares: Query<(Entity, &mut BurningFlare)>,
) {
    for (entity, mut flare) in &mut flares {
        flare.left -= time.delta_secs();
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
        Color::WHITE
    };
    art.repaint(look, color, &mut sprite, &mut anchor);
}
