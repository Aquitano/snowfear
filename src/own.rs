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
    /// Where the other one is, if there are two.
    pub mate: Option<Pos>,
    /// How far they have been pulled up again, 0 to 1.
    pub pulled: f32,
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
    let mate = players.iter().find(|(player, ..)| player.who != party.me);
    *own = Own {
        player: player.clone(),
        tile: pos.tile,
        exposure: exposure.clone(),
        target: target.clone(),
        on_deck: ground.side(player.aboard) == Side::Deck,
        mate: mate.map(|(_, pos, ..)| *pos),
        pulled: mate
            .filter(|(.., target)| target.action == Some(Action::Mate))
            .map_or(0.0, |(.., target)| target.held),
    };
}
