//! Flares. Nothing comes near one while it burns, so they buy time.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    cold::Warms,
    controls::{Button, Controls},
    effects::{Effects, Say, spray},
    ground::{Ground, Side},
    iso::{Layer, Nudge, Pos},
    menu::Menu,
    mouse::Aim,
    player::Player,
    rival::OnRival,
    run::Run,
    sound::{By, Cue, CueAt, by},
    stops::AtStop,
    train::TRAIN_WIDTH,
    view::{Glow, Halo},
};

#[derive(Component)]
pub struct BurningFlare {
    pub left: f32,
}

/// They keep this many tiles away from its light.
#[derive(Component)]
pub struct Shunned(pub f32);

/// The same for a flare.
pub const FEARED: f32 = 4.4;

/// Lit and on its way.
#[derive(Component)]
pub struct ThrownFlare {
    from: Vec2,
    to: Vec2,
    at: f32,
    side: Side,
}

pub const BURNS_FOR: f32 = 14.0;
const FLIES_FOR: f32 = 0.45;
const FARTHEST: f32 = 6.5;

pub fn glow() -> Glow {
    Glow {
        color: Vec3::new(1.0, 0.2, 0.22),
        radius: 190.0,
        power: 1.7,
        flicker: 0.25,
        lift: 6.0,
        in_train: false,
        halo: Some(Halo {
            radius: 60.0,
            power: 0.5,
            lift: 4.0,
        }),
    }
}

pub fn throw_flare(
    mut commands: Commands,
    art: Res<Art>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    aim: Res<Aim>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos)>,
) {
    let (mut player, pos) = player.into_inner();
    let is_able = !menu.is_open()
        && player.leap.is_none()
        && player.placing.is_none()
        && player.dazed == 0.0
        && !player.busy;
    if !controls.of(Button::Flare).just || !is_able {
        return;
    }
    if player.aboard {
        say.write(Say::new("Not in the train. It would burn the floor."));
        return;
    }
    if run.me.flares == 0 {
        cues.write(by(Cue::Clicks));
        say.write(Say::new("No flare left."));
        return;
    }
    run.me.flares -= 1;
    cues.write(by(Cue::FlareLit));
    let way = aim.at.map_or(player.facing * 3.0, |at| at - pos.tile);
    player.facing = way.normalize_or(player.facing);
    player.reach = 0.25;
    player.busy = true;
    // Not through a wall.
    let mut to = pos.tile;
    let way = way.clamp_length(0.8, FARTHEST);
    for _ in 0..16 {
        to = ground.slide(to, way / 16.0, false);
    }
    to.x = to.x.max(TRAIN_WIDTH + 0.3);
    let side = ground.side(false);
    commands.spawn((
        crate::InRun,
        ThrownFlare {
            from: pos.tile,
            to,
            at: 0.0,
            side,
        },
        *pos,
        Layer::NearSide,
        Nudge(1.0),
        art.sprite(Look::FlareStick),
        glow(),
    ));
}

/// One that lies there and burns.
pub fn light_flare(
    commands: &mut Commands,
    art: &Art,
    tile: Vec2,
    side: Side,
    seconds: f32,
) -> Entity {
    let mut flare = commands.spawn((
        crate::InRun,
        BurningFlare { left: seconds },
        Shunned(FEARED),
        Warms {
            reach: 2.5,
            per_second: 3.0,
        },
        Pos {
            tile,
            height: side.floor(),
        },
        side.layer(),
        art.sprite(Look::FlareStick),
        glow(),
    ));
    match side {
        Side::Deck => flare.insert(OnRival),
        _ => flare.insert(AtStop),
    };
    flare.id()
}

pub fn burn_flares(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    mut thrown: Query<(Entity, &mut ThrownFlare, &mut Pos)>,
    mut flares: Query<(Entity, &mut BurningFlare, &mut Glow)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut flare, mut pos) in &mut thrown {
        flare.at += dt / FLIES_FOR;
        let share = flare.at.min(1.0);
        *pos = Pos {
            tile: flare.from.lerp(flare.to, share),
            height: flare.side.floor()
                + 18.0 * (1.0 - share)
                + (share * std::f32::consts::PI).sin() * 30.0,
        };
        if share < 1.0 {
            continue;
        }
        commands.entity(entity).despawn();
        light_flare(&mut commands, &art, flare.to, flare.side, BURNS_FOR);
        let sparks = Color::srgb(1.6, 0.5, 0.4);
        spray(&mut commands, &art, *pos, Layer::NearSide, sparks, 16);
        effects.jolt(1.5);
        cues.write(CueAt {
            cue: Cue::Lands,
            tile: flare.to,
        });
    }
    for (entity, mut flare, mut glow) in &mut flares {
        flare.left -= dt;
        if flare.left < 2.0 {
            glow.flicker = 0.8;
            glow.power = 0.4 + 0.65 * flare.left.max(0.0);
        }
        if flare.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
