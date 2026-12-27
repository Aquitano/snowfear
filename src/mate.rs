//! What the players can do for each other, and what becomes of those who are left behind.

use bevy::prelude::*;

use crate::{
    art::{Art, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Say, flash, ring, spray},
    furnish::put_back,
    ground::Ground,
    interact::{Action, Target},
    iso::{Layer, Pos},
    loot::{Chance, drop_embers},
    party::Party,
    player::Player,
    run::{Ending, Journey, Run},
    sound::{By, Cue, CueAt, by},
    strangers::Stranger,
    train::{DOOR_Y, TRAIN_WIDTH},
    turns::Away,
};

/// How long it takes to pull somebody up, and the warmth they get. Some of it is taken from the one
/// who helps, but never the last of it.
const PULLS_FOR: f32 = 1.6;
const GETS: f32 = 35.0;
const GIVES: f32 = 12.0;
const KEEPS: f32 = 8.0;
/// Embers for whoever helps.
const EARNS: usize = 2;
/// Seconds in which nothing touches somebody who has just got up.
const SPARED: f32 = 1.2;

/// Whoever is not there any more when the train goes on. They already lie where they will be found
/// again, so nothing goes for them, but nobody sees them before `come_back`.
pub fn lose(run: &mut Run, player: &mut Player, at: &mut Pos, ending: Ending) {
    if let Some(placing) = player.placing {
        put_back(run, placing);
    }
    run.on_turn_of(player.who, |run| {
        run.drop_the_core(at.tile);
        run.me.bag.clear();
        (run.me.rider, run.me.is_wounded, run.me.is_out) = (None, false, false);
        run.me.is_gone = true;
        run.fall(ending);
    });
    *player = Player {
        who: player.who,
        // Their keys may still count in this step.
        dazed: 0.2,
        ..default()
    };
    // Beside each other, so that one sees how many they are and whom one pulls up. All of them fit on
    // the tile at the door, where nothing else ever stands.
    let aside = player.who as f32 * Vec2::new(-0.13, 0.13);
    *at = Pos::at(Vec2::new(TRAIN_WIDTH - 0.3, DOOR_Y + 0.3) + aside, FLOOR);
}

/// Whoever is still outside when the train drives off.
pub fn stay_behind(
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    mut banner: ResMut<Banner>,
    mut players: Query<(&mut Player, &mut Pos)>,
) {
    // Beside the other train they are over there, and `rival` knows what becomes of them.
    if run.is_docked() || ground.deck.is_some() || run.ending.is_some() {
        return;
    }
    let mut lost = Vec::new();
    let in_order = players
        .iter_mut()
        .sort_by::<&Player>(|a, b| a.who.cmp(&b.who));
    for (mut player, mut at) in in_order {
        if !player.aboard && player.leap.is_none() {
            lose(&mut run, &mut player, &mut at, Ending::LeftBehind);
            lost.push(player.who);
        }
    }
    if !lost.is_empty() {
        let line = format!("The train left without the {}.", run.names(&lost));
        banner.warn("Left behind", line);
    }
}

/// Whoever has been left behind lies at the side door as soon as nothing is after the others.
pub fn come_back(
    party: Res<Party>,
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    strangers: Query<&Stranger>,
) {
    let gone: Vec<usize> = run.taken().filter(|who| run.is_gone(*who)).collect();
    // The stop they were left at has to be out of the picture.
    let is_on_the_way = matches!(run.journey, Journey::Leg { .. }) && ground.stop.is_none();
    let is_safe = (run.is_docked() || is_on_the_way)
        && run.rival.phase.is_none()
        && !strangers.iter().any(|it| it.aboard && it.is_awake());
    if gone.is_empty() || !is_safe || run.ending.is_some() {
        return;
    }
    for who in &gone {
        run.on_turn_of(*who, |run| run.me.is_gone = false);
    }
    if !gone.contains(&party.me) {
        say.write(Say::new(format!("Pull the {} up.", run.names(&gone))));
    }
    cues.write(Cue::Collapse.at(Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y)));
}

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
        match (run.me.fallen.is_some() && !run.me.is_gone, is_lying) {
            (true, false) => commands.entity(entity).insert(Action::Mate(player.who)),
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
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
    mut others: Query<(&mut Player, &Pos, &Layer), With<Away>>,
) {
    let (mut player, mut target) = player.into_inner();
    if !matches!(target.action, Some(Action::Mate(_))) || player.dazed > 0.0 {
        return;
    }
    // Whoever lies under the pointer.
    let lying = target.entity.and_then(|entity| others.get_mut(entity).ok());
    let Some((mut lying, at, layer)) = lying else {
        return;
    };
    let is_held = controls.of(Button::Use).held;
    player.busy |= is_held;
    if !player.work(&mut target, is_held, time.delta_secs(), PULLS_FOR) {
        return;
    }
    run.me.warmth = (run.me.warmth - GIVES).max(run.me.warmth.min(KEEPS));
    let helper = run.turn();
    run.turn_to(lying.who);
    run.me.fallen = None;
    run.me.warmth = GETS;
    run.me.is_wounded = false;
    run.turn_to(helper);
    (lying.dazed, lying.spared) = (0.0, SPARED);
    let side = ground.side(lying.aboard);
    let earner = Some(helper);
    drop_embers(
        &mut commands,
        &art,
        &mut chance,
        EARNS,
        at.tile,
        side,
        earner,
    );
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
