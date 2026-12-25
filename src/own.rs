//! The player at this computer. The picture, the sound and the interface follow them and nobody else.

use bevy::prelude::*;

use crate::{
    cold::Exposure,
    ground::{Ground, Side},
    interact::Target,
    iso::Pos,
    party::Party,
    player::Player,
};

/// How things stood for them after the last step.
#[derive(Resource, Default)]
pub struct Own {
    pub player: Player,
    pub tile: Vec2,
    pub exposure: Exposure,
    pub target: Target,
    /// On the other train.
    pub on_deck: bool,
    /// Where the others are, with their seats.
    pub others: Vec<(usize, Pos)>,
}

pub fn look_after_own(
    party: Res<Party>,
    players: Query<(&Player, &Pos, &Exposure, &Target)>,
    ground: Res<Ground>,
    mut own: ResMut<Own>,
) {
    let me = players.iter().find(|(player, ..)| player.who == party.me);
    let Some((player, pos, exposure, target)) = me else {
        return;
    };
    let others = players.iter().filter(|(player, ..)| player.who != party.me);
    let mut others: Vec<_> = others.map(|(it, pos, ..)| (it.who, *pos)).collect();
    others.sort_by_key(|(who, _)| *who);
    *own = Own {
        player: player.clone(),
        tile: pos.tile,
        exposure: exposure.clone(),
        target: target.clone(),
        on_deck: ground.side(player.aboard) == Side::Deck,
        others,
    };
}
