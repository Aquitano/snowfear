//! Wounds. They cost warmth, they leave a trail, and only a fire closes them.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    controls::{Button, Controls},
    effects::{Effects, Say, Vanishes, spray},
    ground::{Ground, Side},
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos},
    menu::Menu,
    player::Player,
    rival::OnRival,
    run::Run,
    sound::{By, Cue, by},
    stops::AtStop,
};

/// A drop that something can follow until the snow has covered it.
#[derive(Component)]
pub struct Blood {
    pub left: f32,
}

const RED: Color = Color::srgb(0.42, 0.02, 0.03);
const DROP_SECONDS: f32 = 40.0;
const STAIN_SECONDS: f32 = 25.0;
/// How solid all of it is on the floor.
const STAIN: f32 = 0.85;
const DROPS_EVERY: f32 = 0.55;
/// Warmth that burning a wound shut costs. It never kills.
const BURN_COST: f32 = 8.0;
const AT_THE_STOVE_SECONDS: f32 = 1.0;

pub fn bleed(commands: &mut Commands, art: &Art, at: Pos, side: Side) {
    spray(commands, art, at, side.layer(), RED, 30);
    leave_stain(commands, art, at, side, RED);
}

/// Stays for a while after what left it is gone.
pub fn leave_stain(commands: &mut Commands, art: &Art, at: Pos, side: Side, color: Color) {
    for index in 0..9 {
        let turn = Vec2::from_angle(index as f32 * 2.4);
        let tile = at.tile + turn * 0.09 * index as f32;
        let mut spot = commands.spawn((
            flat_spot(art, color, 6 - index / 2),
            crate::InRun,
            Vanishes::after(STAIN_SECONDS).from(STAIN),
        ));
        lay_down(&mut spot, tile, side);
    }
}

/// Flat on whatever is the ground there.
fn lay_down(spot: &mut EntityCommands, tile: Vec2, side: Side) {
    let height = side.floor();
    match side {
        Side::Snow => spot.insert((AtStop, Pos { tile, height }, Layer::Ground, Nudge(32.5))),
        Side::Train => spot.insert((
            Pos {
                tile,
                height: height + 0.5,
            },
            Layer::Train,
            Nudge(-8.0),
        )),
        Side::Deck => spot.insert((
            OnRival,
            Pos {
                tile,
                height: height + 0.5,
            },
            Layer::NearSide,
            Nudge(-8.0),
        )),
    };
}

fn flat_spot(art: &Art, color: Color, width: i32) -> impl Bundle + use<> {
    let (mut sprite, anchor) = art.sprite(Look::Dot);
    let width = width.max(2) as f32;
    sprite.custom_size = Some(Vec2::new(width, (width / 2.0).round()));
    sprite.color = color.with_alpha(STAIN);
    (sprite, anchor)
}

pub fn drip(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    mut players: Query<(&mut Player, &Pos)>,
    mut drops: Query<(Entity, &mut Blood, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut blood, mut sprite) in &mut drops {
        blood.left -= dt;
        if blood.left <= 0.0 {
            commands.entity(entity).despawn();
        } else if blood.left < 5.0 {
            sprite
                .color
                .set_alpha((blood.left / 5.0 * 4.0).ceil() / 4.0 * STAIN);
        }
    }
    let turn = run.turn();
    for (mut player, pos) in &mut players {
        run.turn_to(player.who);
        if !run.me.is_wounded || player.leap.is_some() {
            continue;
        }
        player.drips_in -= dt;
        if player.drips_in > 0.0 {
            continue;
        }
        player.drips_in = DROPS_EVERY;
        let aside = Vec2::from_angle(pos.tile.element_sum() * 9.0) * 0.12;
        let mut drop = commands.spawn((
            crate::InRun,
            Blood { left: DROP_SECONDS },
            flat_spot(&art, RED, 3),
        ));
        lay_down(&mut drop, pos.tile + aside, ground.side(player.aboard));
    }
    run.turn_to(turn);
}

/// Something urgent that a stove is good for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoveWork {
    Wound,
    Rake,
}

pub fn stove_work(run: &Run, stove: Option<u32>) -> Option<StoveWork> {
    if run.me.is_wounded && run.is_burning() {
        return Some(StoveWork::Wound);
    }
    stove
        .is_some_and(|stove| run.is_burning_wrong(stove))
        .then_some(StoveWork::Rake)
}

/// Holding the key at a stove that is needed for more than its warmth.
pub fn work_at_stove(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Pos, &mut Target)>,
) {
    let (pos, mut target) = player.into_inner();
    if target.action != Some(Action::Stove) {
        return;
    }
    let Some(work) = stove_work(&run, target.thing) else {
        return;
    };
    if !controls.of(Button::Use).held || menu.is_open() {
        target.held = 0.0;
        return;
    }
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / AT_THE_STOVE_SECONDS;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    cues.write(by(Cue::CopyBurns));
    let (color, line) = match work {
        StoveWork::Wound => {
            run.me.is_wounded = false;
            run.me.warmth = (run.me.warmth - BURN_COST).max(run.me.warmth.min(5.0));
            effects.jolt(7.0);
            (Color::srgb(1.0, 0.45, 0.15), "You burn the wound shut.")
        }
        StoveWork::Rake => {
            run.drive_out();
            effects.jolt(5.0);
            (
                Color::srgb(0.4, 1.0, 0.6),
                "Something wet goes up the pipe. The fire is yours again.",
            )
        }
    };
    say.write(Say::new(line));
    spray(&mut commands, &art, *pos, Layer::Train, color, 26);
}
