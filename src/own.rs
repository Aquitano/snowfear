//! The player at this computer. The picture, the sound and the interface follow them and nobody else.

use bevy::prelude::*;

use crate::{
    art::trim::Trim,
    cold::Exposure,
    ground::{Ground, Side},
    interact::{Action, Target},
    iso::Pos,
    party::Party,
    player::Player,
    run::Run,
};

/// How things stood for them after the last step. Whoever has been left behind looks on at somebody
/// else.
#[derive(Resource, Default)]
pub struct Own {
    pub player: Player,
    pub trim: Option<Trim>,
    pub tile: Vec2,
    /// Of the floor under them, in pixels.
    pub height: f32,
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
    run: Res<Run>,
    players: Query<(&Player, &Pos, &Exposure, &Target)>,
    ground: Res<Ground>,
    mut own: ResMut<Own>,
) {
    let me = players.iter().find(|(player, ..)| player.who == party.me);
    let Some((player, pos, exposure, target)) = me else {
        return;
    };
    let others = || players.iter().filter(|(it, ..)| it.who != party.me);
    let pulled = others()
        .filter(|(.., target)| target.action == Some(Action::Mate(party.me)))
        .map(|(.., target)| target.held)
        .fold(0.0, f32::max);
    // Rather at somebody who stands than at somebody who lies there.
    let watched = others()
        .filter(|(it, ..)| run.is_gone(party.me) && !run.is_gone(it.who))
        .min_by_key(|(it, ..)| {
            let lies = run.person(it.who).is_some_and(|it| it.fallen.is_some());
            (lies, it.who)
        });
    let mut others: Vec<_> = others().map(|(it, pos, ..)| (it.who, *pos)).collect();
    others.sort_by_key(|(who, _)| *who);
    let mut now = Own {
        player: player.clone(),
        trim: Trim::worn(party.personal_progress(&run)),
        tile: pos.tile,
        height: pos.height,
        exposure: exposure.clone(),
        target: target.clone(),
        on_deck: false,
        others,
        pulled,
    };
    if let Some((watched, pos, ..)) = watched {
        (now.player.aboard, now.player.stride) = (watched.aboard, watched.stride);
        (now.tile, now.height) = (pos.tile, pos.height);
        (now.exposure, now.target) = (default(), default());
    }
    now.on_deck = ground.side(now.player.aboard) == Side::Deck;
    *own = now;
}
