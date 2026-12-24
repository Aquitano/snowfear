//! What the picture, the sound and the interface follow.

use bevy::prelude::*;

use crate::{
    cold::Exposure,
    ground::{Ground, Side},
    interact::Target,
    iso::Pos,
    player::Player,
};

/// How things stood for the player after the last step.
#[derive(Resource, Default)]
pub struct Own {
    pub player: Player,
    pub tile: Vec2,
    pub exposure: Exposure,
    pub target: Target,
    /// On the other train.
    pub on_deck: bool,
}

pub fn look_after_own(
    player: Option<Single<(&Player, &Pos, &Exposure, &Target)>>,
    ground: Res<Ground>,
    mut own: ResMut<Own>,
) {
    let Some(player) = player else { return };
    let (player, pos, exposure, target) = *player;
    *own = Own {
        player: player.clone(),
        tile: pos.tile,
        exposure: exposure.clone(),
        target: target.clone(),
        on_deck: ground.side(player.aboard) == Side::Deck,
    };
}
