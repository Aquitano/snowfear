//! What two players can do for each other.

use bevy::prelude::*;

use crate::{
    art::Art,
    controls::{Button, Controls},
    effects::{flash, ring, spray},
    interact::{Action, Target},
    iso::{Layer, Pos},
    player::Player,
    run::Run,
    sound::{By, Cue, by},
    turns::Away,
};

/// How long it takes to pull somebody up, and the warmth they get. Some of it is taken from the one
/// who helps, but never the last of it.
const PULLS_FOR: f32 = 1.6;
const GETS: f32 = 35.0;
const GIVES: f32 = 12.0;
const KEEPS: f32 = 8.0;
/// Seconds in which nothing touches somebody who has just got up.
const SPARED: f32 = 1.2;

/// Somebody who lies there can be used like a thing.
pub fn lie(
    mut commands: Commands,
    mut run: ResMut<Run>,
    players: Query<(Entity, &Player, Has<Action>)>,
) {
    if run.players() == 1 {
        return;
    }
    let turn = run.turn();
    for (entity, player, is_lying) in &players {
        run.turn_to(player.who);
        match (run.me.fallen.is_some(), is_lying) {
            (true, false) => commands.entity(entity).insert(Action::Mate),
            (false, true) => commands.entity(entity).remove::<Action>(),
            _ => continue,
        };
    }
    run.turn_to(turn);
}

pub fn pull_up(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&mut Player, &Pos, &Layer, &mut Target, Has<Away>)>,
) {
    let mut both = players.iter_mut();
    let (Some(one), Some(two)) = (both.next(), both.next()) else {
        return;
    };
    let (helper, lying) = if one.4 { (two, one) } else { (one, two) };
    let (mut player, _, _, mut target, _) = helper;
    let (mut lying, at, layer, ..) = lying;
    if target.action != Some(Action::Mate) || player.dazed > 0.0 {
        return;
    }
    if !controls.of(Button::Use).held {
        target.held = 0.0;
        return;
    }
    player.reach = 0.2;
    player.busy = true;
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / PULLS_FOR;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    run.me.warmth = (run.me.warmth - GIVES).max(run.me.warmth.min(KEEPS));
    let Some(mate) = &mut run.mate else { return };
    mate.person.fallen = None;
    mate.person.warmth = GETS;
    mate.person.is_wounded = false;
    (lying.dazed, lying.spared) = (0.0, SPARED);
    cues.write(by(Cue::Lands));
    cues.write(by(Cue::FireFlares));
    let snow = Color::srgb(0.8, 0.86, 0.92);
    spray(&mut commands, &art, *at, *layer, snow, 14);
    let warm = Color::srgb(1.0, 0.7, 0.36);
    spray(&mut commands, &art, *at, *layer, warm, 18);
    ring(&mut commands, &art, *at, *layer, warm, 1.8);
    flash(
        &mut commands,
        *at,
        Vec3::new(1.0, 0.62, 0.3),
        190.0,
        3.6,
        0.9,
    );
}
