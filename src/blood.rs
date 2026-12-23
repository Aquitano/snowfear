//! Wounds. They cost warmth, they leave a trail, and only a fire closes them.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    effects::{Effects, Say, spray},
    interact::{Action, StoveWork, Target, stove_work},
    iso::{Layer, Nudge, Pos},
    journey::Blackout,
    menu::Menus,
    player::Player,
    run::Run,
    sound::{By, Cue},
    stops::AtStop,
};

/// A drop that something can follow until the snow has covered it.
#[derive(Component)]
pub struct Blood {
    pub left: f32,
}

const RED: Color = Color::srgb(0.42, 0.02, 0.03);
const DROP_SECONDS: f32 = 40.0;
const DROPS_EVERY: f32 = 0.55;
/// Warmth that burning a wound shut costs. It never kills.
const BURN_COST: f32 = 8.0;
const AT_THE_STOVE_SECONDS: f32 = 1.0;

pub fn bleed(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    say: &mut MessageWriter<Say>,
    who: usize,
    at: Pos,
) {
    let layer = if at.height > 0.0 {
        Layer::Train
    } else {
        Layer::NearSide
    };
    spray(commands, art, at, layer, RED, 34);
    leave_stain(commands, art, at, layer, RED);
    let person = &mut run.crew[who];
    if !person.is_wounded {
        person.is_wounded = true;
        say.write(Say::to(who, "You're bleeding. They can smell it."));
    }
}

/// Stays for as long as the place does.
pub fn leave_stain(commands: &mut Commands, art: &Art, at: Pos, layer: Layer, color: Color) {
    for index in 0..9 {
        let turn = Vec2::from_angle(index as f32 * 2.4);
        let tile = at.tile + turn * 0.09 * index as f32;
        let mut spot = commands.spawn((flat_spot(art, color, 6 - index / 2), crate::InRun));
        if layer == Layer::Train {
            spot.insert((
                Pos {
                    tile,
                    height: FLOOR + 0.5,
                },
                Layer::Train,
                Nudge(-8.0),
            ));
        } else {
            spot.insert((
                AtStop,
                Pos { tile, height: 0.0 },
                Layer::Ground,
                Nudge(32.5),
            ));
        }
    }
}

fn flat_spot(art: &Art, color: Color, width: i32) -> impl Bundle + use<> {
    let (mut sprite, anchor) = art.sprite(Look::Dot);
    let width = width.max(2) as f32;
    sprite.custom_size = Some(Vec2::new(width, (width / 2.0).round()));
    sprite.color = color.with_alpha(0.85);
    (sprite, anchor)
}

pub fn drip(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut players: Query<(&mut Player, &Pos)>,
    mut drops: Query<(Entity, &mut Blood, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut blood, mut sprite) in &mut drops {
        blood.left -= dt;
        if blood.left <= 0.0 {
            commands.entity(entity).despawn();
        } else if blood.left < 5.0 {
            sprite
                .color
                .set_alpha((blood.left / 5.0 * 4.0).ceil() / 4.0 * 0.85);
        }
    }
    for (mut player, pos) in &mut players {
        if !run.crew[player.who].is_wounded {
            continue;
        }
        player.drips_in -= dt;
        if player.drips_in > 0.0 {
            continue;
        }
        player.drips_in = DROPS_EVERY;
        let aside = Vec2::from_angle(pos.tile.element_sum() * 9.0) * 0.12;
        let tile = pos.tile + aside;
        let mut drop = commands.spawn((
            crate::InRun,
            Blood { left: DROP_SECONDS },
            flat_spot(&art, RED, 3),
        ));
        if player.aboard {
            let height = FLOOR + 0.5;
            drop.insert((Pos { tile, height }, Layer::Train, Nudge(-8.0)));
        } else {
            drop.insert((
                AtStop,
                Pos { tile, height: 0.0 },
                Layer::Ground,
                Nudge(33.0),
            ));
        }
    }
}

pub fn close_wound(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
    who: usize,
    at: Pos,
) {
    let person = &mut run.crew[who];
    person.is_wounded = false;
    person.warmth = (person.warmth - BURN_COST).max(person.warmth.min(5.0));
    effects.jolt(who, 6.0);
    cues.write(By(who, Cue::CopyBurns));
    say.write(Say::to(who, "You burn the wound shut."));
    let layer = if at.height > 0.0 {
        Layer::Train
    } else {
        Layer::NearSide
    };
    spray(commands, art, at, layer, Color::srgb(1.0, 0.45, 0.15), 22);
}

/// Holding the key at a stove that is needed for more than its warmth.
pub fn work_at_stove(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menus: Res<Menus>,
    blackout: Res<Blackout>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&Player, &Pos, &Controls, &mut Target)>,
) {
    for (player, pos, controls, mut target) in &mut players {
        let who = player.who;
        if target.action != Some(Action::Stove) {
            continue;
        }
        let work = stove_work(&run, who, target.thing)
            .filter(|_| controls.grab.held && !menus.holds(who) && !blackout.is_running());
        let Some(work) = work else {
            target.held = 0.0;
            continue;
        };
        target.held_by = Some(Button::Use);
        target.held += time.delta_secs() / AT_THE_STOVE_SECONDS;
        if target.held < 1.0 {
            continue;
        }
        target.held = 0.0;
        match work {
            StoveWork::Wound => close_wound(
                &mut commands,
                &art,
                &mut run,
                &mut effects,
                &mut say,
                &mut cues,
                who,
                *pos,
            ),
            StoveWork::Rake => {
                run.drive_out();
                effects.jolt(who, 4.0);
                cues.write(By(who, Cue::CopyBurns));
                say.write(Say::new(
                    "Something wet goes up the pipe. The fire is yours again.",
                ));
                let green = Color::srgb(0.4, 1.0, 0.6);
                spray(&mut commands, &art, *pos, Layer::Train, green, 30);
            }
        }
    }
}
