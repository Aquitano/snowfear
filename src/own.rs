//! The player at this computer. The picture, the sound and the interface follow them and nobody else.

use bevy::prelude::*;

use crate::{
    cold::Exposure,
    ground::{Ground, Side},
    interact::{Action, Target},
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
    /// How far somebody has pulled them up again, 0 to 1.
    pub pulled: f32,
}

pub fn look_after_own(
    party: Res<Party>,
    players: Query<(Entity, &Player, &Pos, &Exposure, &Target)>,
    ground: Res<Ground>,
    mut own: ResMut<Own>,
) {
    let me = players
        .iter()
        .find(|(_, player, ..)| player.who == party.me);
    let Some((entity, player, pos, exposure, target)) = me else {
        return;
    };
    let others = || players.iter().filter(|(_, it, ..)| it.who != party.me);
    let pulled = others()
        .filter(|(.., target)| target.action == Some(Action::Mate) && target.entity == Some(entity))
        .map(|(.., target)| target.held)
        .fold(0.0, f32::max);
    let mut others: Vec<_> = others().map(|(_, it, pos, ..)| (it.who, *pos)).collect();
    others.sort_by_key(|(who, _)| *who);
    *own = Own {
        player: player.clone(),
        tile: pos.tile,
        exposure: exposure.clone(),
        target: target.clone(),
        on_deck: ground.side(player.aboard) == Side::Deck,
        others,
        pulled,
    };
}
