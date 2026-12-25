//! The bed in the Infirmary: it closes wounds and warms fast, and whoever falls while it is warm gets
//! up on it, once per stop.

use bevy::prelude::*;

use crate::{
    art::Art,
    controls::{Button, Controls},
    effects::{Banner, Say, spray},
    furnish::{put_back, walkable_near},
    ground::Side,
    interact::{Action, Target},
    iso::{Layer, Pos},
    menu::Menu,
    player::Player,
    run::Run,
    sound::{By, Cue, by},
    train::{Compartment, Kind},
};

const BINDS_IN: f32 = 1.2;
/// Warmth it gives each second on top of that of the car.
const WARMS: f32 = 18.0;

impl Run {
    /// Whether somebody who is killed now has another chance.
    pub fn gets_up_again(&self) -> bool {
        let is_there = |kind| self.has_built(kind) && self.is_heated(Compartment::Infirmary.car());
        !self.me.got_up && is_there(Kind::Sickbed)
    }
}

/// As long as the button is down on it.
pub fn lie_down(
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
) {
    let (mut player, mut target) = player.into_inner();
    if target.action != Some(Action::Sickbed) {
        return;
    }
    let is_cold = !run.is_heated(Compartment::Infirmary.car());
    if !controls.of(Button::Use).held || menu.is_open() || is_cold {
        target.held = 0.0;
        return;
    }
    player.busy = true;
    player.reach = 0.2;
    target.held_by = Some(Button::Use);
    let dt = time.delta_secs();
    if run.me.is_wounded {
        target.held += dt / BINDS_IN;
        if target.held >= 1.0 {
            target.held = 0.0;
            run.me.is_wounded = false;
            cues.write(by(Cue::Loaded));
            say.write(Say::new("The wound is closed."));
        }
    } else if !player.is_threatened && run.rival.phase.is_none() {
        run.warm(WARMS * dt);
        target.held = run.warmth_share() / 100.0;
    }
}

pub fn wake_up(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Pos)>,
) {
    let (mut player, mut pos) = player.into_inner();
    if !std::mem::take(&mut player.wakes) {
        return;
    }
    let bed = run
        .belongings
        .iter()
        .find(|thing| thing.kind == Kind::Sickbed);
    let Some(bed) = bed.map(|thing| thing.tile()) else {
        return;
    };
    let line = match player.aboard {
        true => "Somebody has laid you there.",
        false => "Somebody has carried you home. Your bag is still out there.",
    };
    if !player.aboard {
        run.me.bag.clear();
        run.drop_the_core(pos.tile);
    }
    if let Some(placing) = player.placing.take() {
        put_back(&mut run, placing);
    }
    *player = Player {
        who: player.who,
        spared: 1.0,
        ..Player::default()
    };
    *pos = Pos {
        tile: walkable_near(&run, bed).as_vec2() + 0.5,
        height: Side::Train.floor(),
    };
    banner.show("You open your eyes", line);
    banner.is_only_for(player.who);
    cues.write(by(Cue::CopyRises));
    spray(
        &mut commands,
        &art,
        *pos,
        Layer::Train,
        Color::srgb(0.9, 0.92, 0.9),
        16,
    );
}
