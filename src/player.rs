use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    blood::bleed,
    cold::Exposure,
    controls::{Button, Controls},
    effects::{Effects, Say},
    furnish::Placing,
    ground::{Ground, Side},
    interact::Target,
    iso::{Layer, Nudge, Pos, screen_to_tile_direction},
    lamps::Soft,
    learn::Perk,
    menu::Menu,
    mouse::Aim,
    run::{Ending, Run},
    sound::{By, Cue, by},
    stops::AtStop,
    strangers::{Leap, Stranger},
    traces::Treads,
    train::TRAIN_WIDTH,
    view::{Glow, Halo, Mood},
};

#[derive(Component, Clone, Debug)]
pub struct Player {
    pub aboard: bool,
    pub facing: Vec2,
    pub stride: f32,
    /// Counts down through the visible swing, then through the recovery.
    pub swing: f32,
    /// Knocked off balance.
    pub dazed: f32,
    /// Seconds in which nothing hurts, right after something did. A crowd takes turns.
    pub spared: f32,
    /// Pushed this way, in tiles per second.
    pub shove: Vec2,
    pub dash: Option<Dash>,
    /// Seconds until the next dash.
    pub rests: f32,
    /// On the way from one train to the other.
    pub leap: Option<Leap>,
    /// The hands have done something in this step already.
    pub busy: bool,
    /// What they are about to put down.
    pub placing: Option<Placing>,
    /// Something hunts aboard.
    pub is_threatened: bool,
    /// Seconds until the next drop falls from a wound.
    pub drips_in: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Dash {
    way: Vec2,
    left: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            aboard: true,
            facing: Vec2::Y,
            stride: 0.0,
            swing: 0.0,
            dazed: 0.0,
            spared: 0.0,
            shove: Vec2::ZERO,
            dash: None,
            rests: 0.0,
            leap: None,
            busy: false,
            placing: None,
            is_threatened: false,
            drips_in: 0.0,
        }
    }
}

impl Player {
    /// Nothing touches somebody who dashes.
    pub fn is_dashing(&self) -> bool {
        self.dash.is_some()
    }
}

#[derive(Component)]
pub struct BurningFlare {
    pub left: f32,
}

const OWN_LIGHT: f32 = 0.42;
const FLARE_SECONDS: f32 = 9.0;
const DASH_SECONDS: f32 = 0.17;
const DASH_SPEED: f32 = 13.0;
const DASH_RESTS: f32 = 0.75;
const LEAP_SECONDS: f32 = 0.42;

pub fn spawn_player(commands: &mut Commands, art: &Art, run: &Run) {
    commands.spawn((
        crate::InRun,
        Player::default(),
        Target::default(),
        Exposure::default(),
        Treads::default(),
        Pos::new(1.6, 2.2, FLOOR),
        Layer::Train,
        art.sprite(Look::Survivor {
            skin: run.skins[0],
            direction: 2,
            frame: 0,
            load: 0,
            bar: true,
        }),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.82, 0.58),
            radius: 104.0,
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

/// Takes the hands off whatever the last step was about.
pub fn free_hands(mut player: Single<&mut Player>) {
    player.busy = false;
}

pub fn walk(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    aim: Res<Aim>,
    run: Res<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Pos), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &Pos), Without<Player>>,
) {
    let dt = time.delta_secs().min(0.05);
    let (mut player, mut pos) = player.into_inner();
    player.swing = (player.swing - dt).max(0.0);
    player.dazed = (player.dazed - dt).max(0.0);
    player.spared = (player.spared - dt).max(0.0);
    player.rests = (player.rests - dt).max(0.0);

    if let Some(leap) = &mut player.leap {
        let (place, is_over) = leap.go_on(dt);
        let aboard = leap.aboard;
        *pos = place;
        if is_over {
            player.leap = None;
            player.aboard = aboard;
            pos.height = FLOOR;
            effects.jolt(4.0);
            cues.write(by(Cue::Lands));
        }
        return;
    }
    if player.shove.length() > 0.2 {
        let step = player.shove * dt;
        pos.tile = ground.slide(pos.tile, step, player.aboard);
        player.shove *= (-11.0 * dt).exp();
    }

    let wants = screen_to_tile_direction(controls.walk);
    let direction = if menu.is_open() { Vec2::ZERO } else { wants };
    if let Some(dash) = &mut player.dash {
        dash.left -= dt;
        let (way, left) = (dash.way, dash.left);
        pos.tile = ground.slide(pos.tile, way * DASH_SPEED * dt, player.aboard);
        let (sprite, anchor) = art.sprite(Look::Dot);
        let color = Color::srgba(0.86, 0.92, 0.97, 0.8);
        commands.spawn((
            crate::InRun,
            Sprite {
                color,
                custom_size: Some(Vec2::splat(3.0)),
                ..sprite
            },
            anchor,
            crate::effects::Particle {
                drift: -way,
                rise: 20.0,
                gravity: 90.0,
                left: 0.3,
            },
            Pos {
                tile: pos.tile,
                height: pos.height + 6.0,
            },
            ground.side(player.aboard).layer(),
            Nudge(-0.5),
        ));
        if run.has(Perk::Slip) {
            for (mut other, at) in &mut strangers {
                if other.can_be_hurt() && at.tile.distance(pos.tile) < 0.8 {
                    other.hurt(run.blow() * 0.35, way * 3.0, false);
                }
            }
        }
        if left <= 0.0 {
            player.dash = None;
        }
        return;
    }
    let dashes = controls.of(Button::Dash).just && player.rests == 0.0 && player.dazed == 0.0;
    if dashes && !menu.is_open() {
        let farther = if run.has(Perk::Slip) { 1.45 } else { 1.0 };
        let way = if direction == Vec2::ZERO {
            player.facing
        } else {
            direction
        };
        player.dash = Some(Dash {
            way,
            left: DASH_SECONDS * farther,
        });
        player.rests = DASH_RESTS;
        cues.write(by(Cue::Dashes));
        return;
    }

    // The eyes follow the pointer, whichever way the feet go.
    let looks_at = aim.at.map(|at| at - pos.tile).and_then(Vec2::try_normalize);
    if player.swing == 0.0 && !menu.is_open() {
        player.facing = looks_at
            .or(direction.try_normalize())
            .unwrap_or(player.facing);
    }
    if direction == Vec2::ZERO || player.dazed > 0.0 {
        player.stride = 0.0;
        return;
    }
    let slowed = if player.swing > 0.0 { 0.6 } else { 1.0 };
    let before = pos.tile;
    let step = direction * run.walking_speed() * slowed * dt;
    pos.tile = ground.slide(pos.tile, step, player.aboard);
    let moved = pos.tile.distance(before);
    player.stride = if moved > 0.0 {
        player.stride + moved * 2.6
    } else {
        0.0
    };
}

pub fn leap(player: &mut Player, from: Vec2, to: Vec2, aboard: bool) {
    player.dash = None;
    player.facing = (to - from).normalize_or(player.facing);
    player.leap = Some(Leap {
        from,
        to,
        at: 0.0,
        seconds: LEAP_SECONDS,
        aboard,
    });
}

/// Takes warmth out of the player, with all that belongs to it. Says whether it got through.
pub fn hurt(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    player: &mut Player,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
    at: Pos,
    damage: f32,
    push: Vec2,
) -> bool {
    let is_safe = player.is_dashing() || player.leap.is_some() || player.spared > 0.0;
    if is_safe || run.ending.is_some() {
        return false;
    }
    player.spared = 0.55;
    run.me.warmth -= damage;
    player.dazed = player.dazed.max(0.16);
    player.shove += push;
    effects.jolt(4.0 + damage * 0.2);
    effects.freeze(3);
    cues.write(by(Cue::Grabbed));
    let side = if player.aboard {
        Side::Train
    } else {
        Side::Snow
    };
    let side = if at.height > 0.0 && !player.aboard {
        Side::Deck
    } else {
        side
    };
    bleed(commands, art, at, side);
    if run.me.warmth > 0.0 {
        return true;
    }
    if run.has(Perk::Heart) && !run.me.got_up {
        run.me.got_up = true;
        run.me.warmth = run.max_warmth() * 0.5;
        run.me.is_wounded = false;
        effects.dark = 0.6;
        say.write(Say::new("Your heart stops. The other one does not."));
        return false;
    }
    run.ending = Some(Ending::Killed);
    cues.write(by(Cue::Collapse));
    true
}

/// A flare drives them back for a while. Aboard it goes to the floor as well.
pub fn light_flare(
    mut commands: Commands,
    art: Res<Art>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Player, &Pos)>,
) {
    let (player, pos) = *player;
    if !controls.of(Button::Flare).just || menu.is_open() || player.leap.is_some() {
        return;
    }
    if player.aboard {
        say.write(Say::new("Not in here."));
        return;
    }
    if run.me.flares == 0 {
        say.write(Say::new("No flare left."));
        return;
    }
    run.me.flares -= 1;
    cues.write(by(Cue::FlareLit));
    let mut ahead = ground.slide(pos.tile, player.facing * 0.8, false);
    ahead.x = ahead.x.max(TRAIN_WIDTH + 0.3);
    let side = ground.side(false);
    let mut flare = commands.spawn((
        crate::InRun,
        BurningFlare {
            left: FLARE_SECONDS,
        },
        crate::cold::Warms {
            reach: 2.5,
            per_second: 3.0,
        },
        Pos {
            tile: ahead,
            height: side.floor(),
        },
        side.layer(),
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
    match side {
        Side::Deck => flare.insert(crate::rival::OnRival),
        _ => flare.insert(AtStop),
    };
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
    ground: Res<Ground>,
    player: Single<(
        &Player,
        &mut Pos,
        &mut Layer,
        &mut Sprite,
        &mut bevy::sprite::Anchor,
    )>,
) {
    let (player, mut pos, mut layer, mut sprite, mut anchor) = player.into_inner();
    let side = ground.side(player.aboard);
    if player.leap.is_none() {
        pos.height = match side {
            Side::Train | Side::Deck => FLOOR,
            // Down the step beside the door.
            Side::Snow => (FLOOR - (pos.tile.x - TRAIN_WIDTH - 0.4) * 16.0).clamp(0.0, FLOOR),
        };
    }
    layer.set_if_neq(match player.leap {
        Some(_) => Layer::NearSide,
        None => side.layer(),
    });
    let frame = match player.stride {
        _ if player.is_swinging() || player.leap.is_some() => 4,
        0.0 => 0,
        stride => (stride as u32 % 4) as u8,
    };
    let look = Look::Survivor {
        skin: run.skins[0],
        direction: direction_index(player.facing),
        frame,
        load: run.me.bag.len().div_ceil(4).min(2) as u8,
        bar: true,
    };
    let color = match run.warmth_share() {
        _ if player.dazed > 0.0 => Color::srgb(1.8, 0.7, 0.7),
        _ if player.is_dashing() => Color::srgb(1.3, 1.4, 1.6),
        ..15.0 => Color::srgb(0.76, 0.9, 1.14),
        ..35.0 => Color::srgb(0.86, 0.95, 1.12),
        _ => Color::WHITE,
    };
    art.repaint(look, color, &mut sprite, &mut anchor);
}
