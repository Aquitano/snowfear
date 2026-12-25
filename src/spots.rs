//! What single stops have that no other has, and what one can do with it.

use bevy::prelude::*;

use crate::{
    art::Art,
    controls::{Button, Controls},
    effects::{Effects, Say, spray},
    flare::Shunned,
    interact::{Action, Target},
    iso::{Layer, Pos, by_place},
    menu::Menu,
    player::Player,
    sound::{By, Cue, CueAt, by},
    strangers::Stranger,
    view::{Glow, Halo},
};

/// The switch of the floodlights, and for how many seconds they still burn.
#[derive(Component, Default)]
pub struct Mains(f32);

#[derive(Component)]
pub struct Floodlight;

const SWITCH_SECONDS: f32 = 0.9;
const FLOODS_BURN: f32 = 42.0;
/// They go out one after the other, with so many seconds between two of them.
const NEXT_GOES_AFTER: f32 = 3.5;
/// So many seconds before that, a lamp begins to flicker.
const FLICKERS_FOR: f32 = 3.0;
const FLOOD_REACH: f32 = 7.5;

pub fn mains() -> (Mains, Action) {
    (Mains::default(), Action::Mains)
}

fn flood() -> Glow {
    Glow {
        color: Vec3::new(0.86, 0.95, 1.0),
        radius: 250.0,
        power: 1.9,
        flicker: 0.03,
        lift: 60.0,
        in_train: false,
        halo: Some(Halo {
            radius: 46.0,
            power: 0.75,
            lift: 116.0,
        }),
    }
}

pub fn throw_the_switch(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
    mut switches: Query<(Entity, &mut Mains, &Pos)>,
    mut strangers: Query<&mut Stranger>,
) {
    let (mut player, mut target) = player.into_inner();
    if target.action != Some(Action::Mains) || menu.is_open() {
        return;
    }
    if !controls.of(Button::Use).held {
        target.held = 0.0;
        return;
    }
    player.reach = 0.2;
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / SWITCH_SECONDS;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    let Some((entity, mut mains, at)) = target.entity.and_then(|it| switches.get_mut(it).ok())
    else {
        return;
    };
    mains.0 = FLOODS_BURN;
    // Until the lamps are out again.
    commands.entity(entity).remove::<Action>();
    effects.jolt(6.0);
    cues.write(by(Cue::HitsIron));
    let sparks = Color::srgb(1.3, 1.6, 2.0);
    spray(&mut commands, &art, *at, Layer::NearSide, sparks, 18);
    say.write(Say::new("Light. It will not last."));
    // Everybody has seen that.
    for mut other in &mut strangers {
        if !other.aboard {
            other.rouse();
        }
    }
}

pub fn burn_floods(
    mut commands: Commands,
    time: Res<Time>,
    mut cues: MessageWriter<CueAt>,
    mut switches: Query<(Entity, &mut Mains)>,
    mut lamps: Query<(Entity, &Pos, Option<&mut Glow>), With<Floodlight>>,
) {
    let Ok((switch, mut mains)) = switches.single_mut() else {
        return;
    };
    if mains.0 <= 0.0 {
        return;
    }
    mains.0 = (mains.0 - time.delta_secs()).max(0.0);
    if mains.0 == 0.0 {
        commands.entity(switch).insert(Action::Mains);
    }
    // The one furthest from the track goes out first, so there is a way home until the end.
    let in_order = lamps.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (index, (lamp, at, glow)) in in_order.enumerate() {
        let left = mains.0 - index as f32 * NEXT_GOES_AFTER;
        let mut sounds = |cue: Cue| {
            cues.write(CueAt { cue, tile: at.tile });
        };
        match glow {
            None if left > 0.0 => {
                commands
                    .entity(lamp)
                    .insert((flood(), Shunned(FLOOD_REACH)));
                sounds(Cue::LampsCatch);
            }
            Some(_) if left <= 0.0 => {
                commands.entity(lamp).remove::<(Glow, Shunned)>();
                sounds(Cue::Clicks);
            }
            Some(mut glow) if left < FLICKERS_FOR && glow.flicker < 0.5 => {
                glow.flicker = 0.85;
                glow.power *= 0.75;
            }
            _ => {}
        }
    }
}
