//! What grows on the one thing in the train that draws the warmth out of its car. Nobody says a
//! word about it, but whoever looks finds it.

use bevy::prelude::*;

use crate::{
    art::{Art, models::FLOOR},
    cold::Exposure,
    effects::speck,
    haunt::Haunt,
    iso::{Layer, Nudge, Pos},
    room::{Shown, When},
    run::Run,
    sound::{Cue, CueAt},
    train::{TRAIN_WIDTH, car_at},
};

/// Crystals in the end, and seconds from one to the next.
const CRYSTALS: u32 = 190;
const EVERY: f32 = 0.16;
/// Around the thing, in tiles.
const SPREADS: f32 = 2.1;
/// Warmth lost from one tick of the gauge to the next, out of 100.
const TICKS_EVERY: f32 = 2.0;

#[derive(Component)]
pub struct Crystal;

#[derive(Default)]
pub struct Growth {
    /// What it grows on, and where that stands.
    on: Option<(u32, Vec2)>,
    grown: u32,
    next: f32,
}

pub fn grow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    crystals: Query<Entity, With<Crystal>>,
    mut growth: Local<Growth>,
) {
    let on = match run.haunt() {
        Some(Haunt::Cold { thing }) => run
            .belonging(thing)
            .filter(|thing| !thing.is_lifted)
            .map(|thing| (thing.id, thing.tile())),
        _ => None,
    };
    if growth.on != on {
        for crystal in &crystals {
            commands.entity(crystal).despawn();
        }
        *growth = Growth { on, ..default() };
    }
    let Some((_, middle)) = on else {
        return;
    };
    growth.next -= time.delta_secs();
    if growth.next > 0.0 || growth.grown >= CRYSTALS {
        return;
    }
    growth.next = EVERY;
    growth.grown += 1;
    let share = growth.grown as f32 / CRYSTALS as f32;
    let uneven = |by: f32| (growth.grown as f32 * by).fract();
    // In spurs, like frost on a window, and not as a disc.
    let spur = (uneven(0.618) * 9.0).floor() / 9.0 + 0.05 * uneven(0.414);
    let way = Vec2::from_angle(spur * std::f32::consts::TAU);
    let tile = middle + way * (0.35 + SPREADS * share.sqrt() * (0.35 + 0.65 * uneven(0.732)));
    let is_on_the_floor =
        (0.05..TRAIN_WIDTH - 0.05).contains(&tile.x) && car_at(tile.y) == car_at(middle.y);
    if !is_on_the_floor {
        return;
    }
    let shown = Shown {
        car: car_at(middle.y),
        when: When::Inside,
    };
    let (long, short) = (4.0 - 2.0 * share, 1.0 + (growth.grown % 2) as f32);
    for size in [Vec2::new(long, short), Vec2::new(short, long * 0.7)] {
        let (in_run, mut sprite, anchor) = speck(&art, Color::srgb(0.72, 0.93, 1.25), 1.0);
        sprite.custom_size = Some(size.round().max(Vec2::ONE));
        commands.spawn((
            in_run,
            Crystal,
            shown,
            Pos {
                tile,
                height: FLOOR + 0.5,
            },
            Layer::Train,
            Nudge(-8.0),
            Visibility::Hidden,
            sprite,
            anchor,
        ));
    }
}

/// The gauge ticks beside a burning stove, which it does for no other reason.
pub fn tick(
    run: Res<Run>,
    mut cues: MessageWriter<CueAt>,
    player: Single<(&Pos, &mut Exposure)>,
    mut last: Local<i32>,
) {
    let (pos, mut exposure) = player.into_inner();
    let now = (run.warmth_share() / TICKS_EVERY).ceil() as i32;
    let before = std::mem::replace(&mut *last, now);
    if exposure.is_drained && now < before {
        exposure.ticks = exposure.ticks.wrapping_add(1);
        cues.write(CueAt {
            cue: Cue::Ticks,
            tile: pos.tile,
        });
    }
}
