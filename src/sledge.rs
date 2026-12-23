//! A sledge with two ropes. What is on it takes no room in a bag, and one person can hardly move it.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    effects::{Effects, Say, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    player::Player,
    run::{Journey, Loot, Run},
    sound::{By, Cue},
    train::{DOOR_Y, TRAIN_WIDTH},
};

#[derive(Component)]
pub struct Sledge {
    pub load: Loot,
    /// How much of it there is.
    pub amount: u32,
    pub along_x: bool,
}

/// One piece of the rope between a player and the sledge.
#[derive(Component)]
pub struct RopePiece {
    who: usize,
    /// 0 at the hand, 1 at the sledge.
    along: f32,
}

const ROPE_LENGTH: f32 = 1.5;
const ROPE_PIECES: usize = 14;
/// Close enough to the door to be lifted in, in tiles.
const LOADING_REACH: f32 = 1.9;

/// Walking speed of someone with a rope over the shoulder.
pub fn pace(hands: usize) -> f32 {
    if hands > 1 { 2.7 } else { 0.6 }
}

impl Sledge {
    pub fn look(&self) -> Look {
        Look::Sledge {
            coal: self.load == Loot::Coal,
            along_x: self.along_x,
        }
    }
}

/// Moves the sledge so that `hand` is no further away than the rope is long. Returns where the
/// sledge ends up, and where the hand does if the sledge is stuck.
pub fn pull(ground: &Ground, sledge: Vec2, hand: Vec2) -> (Vec2, Vec2) {
    let away = hand - sledge;
    let too_far = away.length() - ROPE_LENGTH;
    if too_far <= 0.0 {
        return (sledge, hand);
    }
    let moved = ground.slide(sledge, away.normalize() * too_far, false);
    let still = hand - moved;
    let left = still.length() - ROPE_LENGTH;
    if left <= 0.02 {
        return (moved, hand);
    }
    (moved, ground.slide(hand, -still.normalize() * left, false))
}

pub fn haul(
    mut commands: Commands,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut sledges: Query<(
        Entity,
        &mut Sledge,
        &mut Pos,
        &mut Sprite,
        &mut bevy::sprite::Anchor,
    )>,
    mut players: Query<(&mut Player, &mut Pos), Without<Sledge>>,
) {
    if !matches!(run.journey, Journey::Docked(_)) {
        return;
    }
    for (entity, mut sledge, mut pos, mut sprite, mut anchor) in &mut sledges {
        let before = pos.tile;
        let mut pulled = false;
        for (player, mut hand) in &mut players {
            if player.rope == Some(entity) {
                pulled = true;
                (pos.tile, hand.tile) = pull(&ground, pos.tile, hand.tile);
            }
        }
        let moved = (pos.tile - before).abs();
        if moved.max_element() > 0.001 {
            sledge.along_x = moved.x > moved.y;
        }
        art.repaint(sledge.look(), Color::WHITE, &mut sprite, &mut anchor);

        let door = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y);
        if !pulled || pos.tile.distance(door) > LOADING_REACH {
            continue;
        }
        let what = match sledge.load {
            Loot::Coal => {
                run.coal += sledge.amount;
                "coal"
            }
            Loot::Wood => {
                run.wood += sledge.amount;
                "wood"
            }
            _ => {
                run.scrap += sledge.amount;
                "scrap"
            }
        };
        for (mut player, _) in &mut players {
            if player.rope == Some(entity) {
                player.rope = None;
                run.crew[player.who].tally.carried += 1;
                effects.jolt(player.who, 2.5);
                cues.write(By(player.who, Cue::Found));
            }
        }
        commands.entity(entity).despawn();
        let snow = Color::srgb_u8(214, 220, 224);
        spray(&mut commands, &art, *pos, Layer::NearSide, snow, 18);
        say.write(Say::new(format!(
            "Sledge unloaded. +{} {what}.",
            sledge.amount
        )));
    }
}

pub fn spawn_rope(commands: &mut Commands, art: &Art, who: usize) {
    for piece in 0..ROPE_PIECES {
        let (mut sprite, anchor) = art.sprite(Look::Dot);
        sprite.color = Color::srgb_u8(120, 98, 70);
        sprite.custom_size = Some(Vec2::new(2.0, 1.0));
        commands.spawn((
            crate::InRun,
            RopePiece {
                who,
                along: (piece as f32 + 0.5) / ROPE_PIECES as f32,
            },
            Pos::default(),
            Layer::NearSide,
            Nudge(0.3),
            Visibility::Hidden,
            sprite,
            anchor,
        ));
    }
}

pub fn pose_ropes(
    players: Query<(&Player, &Pos), Without<RopePiece>>,
    sledges: Query<&Pos, (With<Sledge>, Without<RopePiece>)>,
    mut pieces: Query<(&RopePiece, &mut Pos, &mut Visibility)>,
) {
    for (piece, mut pos, mut visibility) in &mut pieces {
        let ends = players
            .iter()
            .find(|(player, _)| player.who == piece.who)
            .and_then(|(player, hand)| Some((hand, sledges.get(player.rope?).ok()?)));
        visibility.set_if_neq(match ends {
            Some(_) => Visibility::Inherited,
            None => Visibility::Hidden,
        });
        let Some((hand, sledge)) = ends else {
            continue;
        };
        let slack = 1.0 - (hand.tile.distance(sledge.tile) / ROPE_LENGTH).min(1.0);
        let sag = (piece.along * std::f32::consts::PI).sin() * (2.0 + slack * 9.0);
        *pos = Pos {
            tile: hand.tile.lerp(sledge.tile, piece.along),
            height: ((hand.height + 22.0).lerp(sledge.height + 5.0, piece.along) - sag).max(0.0),
        };
    }
}
