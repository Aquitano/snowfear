//! The player at this computer. The picture, the sound and the interface follow them and nobody else.

use bevy::prelude::*;

use crate::{
    cold::Exposure,
    interact::Target,
    iso::Pos,
    menu::{Menu, Menus},
    party::Party,
    player::{Mate, Player, other_than},
    run::{Person, Run},
};

/// How things stood for them after the last step.
#[derive(Resource, Default)]
pub struct Own {
    pub player: Player,
    pub tile: Vec2,
    pub person: Person,
    pub exposure: Exposure,
    pub target: Target,
    pub menu: Menu,
    /// The other one, if there are two.
    pub mate: Option<Mate>,
}

pub fn look_after_own(
    party: Res<Party>,
    run: Res<Run>,
    menus: Res<Menus>,
    players: Query<(&Player, &Pos, &Exposure, &Target)>,
    mut own: ResMut<Own>,
) {
    let crew: Vec<Mate> = players
        .iter()
        .map(|(player, pos, ..)| Mate::of(player, pos))
        .collect();
    let me = players.iter().find(|(player, ..)| player.who == party.me);
    // On the title page there is only one figure, whoever sits here.
    let Some((player, pos, exposure, target)) = me.or(players.iter().next()) else {
        return;
    };
    *own = Own {
        player: player.clone(),
        tile: pos.tile,
        person: run.crew[player.who].clone(),
        exposure: exposure.clone(),
        target: target.clone(),
        menu: menus.0[party.me].clone(),
        mate: other_than(&crew, player.who),
    };
}
