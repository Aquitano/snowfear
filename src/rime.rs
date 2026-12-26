//! What grows on the one thing in the train that draws the warmth out of its car. Whoever
//! looks finds it. And the air of the cars that are full of ice.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    cold::Exposure,
    effects::{Cloud, Particle, Say, Settles, flash_shown, speck},
    fire::Heat,
    haunt::Haunt,
    iso::{Layer, Nudge, Pos},
    own::Own,
    room::{Shown, When},
    run::{Belonging, Run},
    sound::{Cue, CueAt},
    train::{CARS, Compartment, TRAIN_WIDTH, car_at, car_start},
};

/// Crystals in the end, and seconds from one to the next.
const CRYSTALS: u32 = 190;
const EVERY: f32 = 0.16;
/// Around the thing, in tiles.
const SPREADS: f32 = 2.1;
/// Warmth lost from one tick of the gauge to the next, out of 100.
const TICKS_EVERY: f32 = 2.0;
/// Ticks until somebody says it.
const SPEAKS_AFTER: u32 = 8;
/// Seconds from one gleam of the frost to the next, and how long each takes.
const GLEAMS_EVERY: f32 = 3.6;
const GLEAMS_FOR: f32 = 0.7;

#[derive(Component)]
pub struct Crystal;

#[derive(Default)]
pub struct Growth {
    /// What it grows on, and where that stands.
    on: Option<(u32, Vec2)>,
    grown: u32,
    next: f32,
    gleams_in: f32,
}

/// What draws the warmth, unless somebody carries it.
fn what_drains(run: &Run) -> Option<&Belonging> {
    let Some(Haunt::Cold { thing }) = run.haunt() else {
        return None;
    };
    run.belonging(thing).filter(|thing| !thing.is_lifted)
}

fn drain_hint(episode_ticks: u32, thing: Option<&Belonging>) -> Option<String> {
    episode_ticks.is_multiple_of(SPEAKS_AFTER).then_some(())?;
    Some(match thing.filter(|_| episode_ticks > SPEAKS_AFTER) {
        Some(thing) => format!("The {} takes the warmth.", thing.kind.make().name),
        None => "The pipes are hot. Something in here takes the warmth.".into(),
    })
}

pub fn grow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    crystals: Query<Entity, With<Crystal>>,
    mut growth: Local<Growth>,
) {
    let on = what_drains(&run).map(|thing| (thing.id, thing.tile()));
    if growth.on != on {
        for crystal in &crystals {
            commands.entity(crystal).despawn();
        }
        *growth = Growth {
            on,
            gleams_in: GLEAMS_EVERY,
            ..default()
        };
    }
    let Some((_, middle)) = on else {
        return;
    };
    growth.gleams_in -= time.delta_secs();
    if growth.gleams_in <= 0.0 {
        growth.gleams_in += GLEAMS_EVERY;
        // Light and no brighter color, since the canvas has nothing brighter than white.
        let at = Pos {
            tile: middle,
            height: FLOOR,
        };
        let color = Vec3::new(0.3, 0.7, 1.0);
        flash_shown(
            &mut commands,
            at,
            Shown {
                car: car_at(middle.y),
                when: When::Inside,
            },
            color,
            90.0,
            1.1,
            GLEAMS_FOR,
        );
    }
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
    mut say: MessageWriter<Say>,
    player: Single<(&Pos, &mut Exposure)>,
    mut last: Local<i32>,
    mut episode_ticks: Local<u32>,
    mut drainer: Local<Option<u32>>,
) {
    let (pos, mut exposure) = player.into_inner();
    let now = (run.warmth_share() / TICKS_EVERY).ceil() as i32;
    let before = std::mem::replace(&mut *last, now);
    let current_drainer = what_drains(&run).map(|thing| thing.id);
    if *drainer != current_drainer {
        *drainer = current_drainer;
        *episode_ticks = 0;
    }
    if !exposure.is_drained {
        *drainer = None;
        *episode_ticks = 0;
        return;
    }
    if now < before {
        *episode_ticks += 1;
        exposure.ticks = exposure.ticks.wrapping_add(1);
        // Whoever has stood in it for a while would otherwise take it for a broken radiator. Only the
        // first time they are left to find it themselves.
        if let Some(line) = drain_hint(*episode_ticks, what_drains(&run)) {
            say.write(Say::new(line));
        }
        cues.write(CueAt {
            cue: Cue::Ticks,
            tile: pos.tile,
        });
    }
}

/// Seconds between two of the small things that move in the air of a car.
const STIRS_EVERY: f32 = 0.11;
/// Farther away than this along the train nobody sees them.
const SEEN_FROM: f32 = 13.0;

/// Cold air rolls over the threshold of a frozen car and glitters in it, and water drips where it
/// thaws.
pub fn stir(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    own: Res<Own>,
    mut next: Local<f32>,
    mut count: Local<u32>,
) {
    *next -= time.delta_secs();
    if *next > 0.0 || !own.player.aboard {
        return;
    }
    *next = STIRS_EVERY;
    *count = count.wrapping_add(1);
    let turn = *count;
    let uneven = |by: f32| (turn as f32 * by).fract();
    for car in 1..CARS {
        let start = car_start(car);
        let middle = start + 4.5;
        if (own.tile.y - middle).abs() > SEEN_FROM {
            continue;
        }
        let anywhere = Vec2::new(0.2 + 3.6 * uneven(0.618), start + 0.3 + 8.4 * uneven(0.414));
        if run.heat(car) == Heat::Thawing {
            // From the ceiling and the far wall, less and less of it.
            if uneven(0.271) < run.ice[car] + 0.15 {
                commands.spawn((
                    speck(&art, Color::srgb(0.5, 0.72, 0.95), 1.0),
                    Particle {
                        drift: Vec2::ZERO,
                        rise: 0.0,
                        gravity: 210.0,
                        left: 0.9,
                    },
                    Settles(FLOOR),
                    Pos {
                        tile: anywhere,
                        height: FLOOR + 46.0,
                    },
                    Layer::Train,
                    Nudge(0.4),
                ));
            }
            if turn.is_multiple_of(5) {
                let from = Compartment::of(car).radiator();
                puff(&mut commands, &art, from, Vec2::X * 0.35, 13.0, 0.3);
            }
            continue;
        }
        if run.ice[car] < 0.5 {
            continue;
        }
        let glitter = Color::srgb(0.85, 1.1, 1.35).with_alpha(0.8);
        commands.spawn((
            speck(&art, glitter, 1.0),
            Particle {
                drift: Vec2::new(0.1, -0.16),
                rise: -7.0,
                gravity: 0.0,
                left: 2.4,
            },
            Settles(FLOOR),
            Pos {
                tile: anywhere,
                height: FLOOR + 12.0 + 26.0 * uneven(0.732),
            },
            Layer::Train,
            Nudge(0.4),
        ));
        // It rolls towards the warmer side.
        if turn.is_multiple_of(6) && run.ice[car - 1] < run.ice[car] {
            let from = Pos::new(1.2 + 1.6 * uneven(0.618), start - 0.2, FLOOR);
            puff(&mut commands, &art, from, Vec2::NEG_Y * 0.8, 2.0, 0.42);
        }
    }
}

fn puff(commands: &mut Commands, art: &Art, from: Pos, drift: Vec2, rise: f32, alpha: f32) {
    const LASTS: f32 = 2.1;
    let (mut sprite, anchor) = art.sprite(Look::Puff((from.tile.x * 10.0) as u8 % 3));
    sprite.color = Color::srgba(0.86, 0.95, 1.0, 0.0);
    commands.spawn((
        crate::InRun,
        Particle {
            drift,
            rise,
            gravity: 0.0,
            left: LASTS,
        },
        Cloud {
            seconds: LASTS,
            from: Vec2::new(12.0, 7.0),
            to: Vec2::new(38.0, 16.0),
            alpha,
        },
        from,
        Layer::Train,
        Nudge(0.8),
        sprite,
        anchor,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::{Kind, Place};

    #[test]
    fn a_new_drain_episode_starts_with_a_generic_hint() {
        let thing = Belonging {
            id: 1,
            kind: Kind::Cactus,
            place: Place::new(3, 6),
            mark: 0,
            is_lifted: false,
            paid: Kind::Cactus.make().cost,
            cracks: 0,
        };
        assert_eq!(
            drain_hint(8, Some(&thing)).as_deref(),
            Some("The pipes are hot. Something in here takes the warmth.")
        );
        assert_eq!(
            drain_hint(16, Some(&thing)).as_deref(),
            Some("The cactus takes the warmth.")
        );
        assert_eq!(
            drain_hint(8, Some(&thing)).as_deref(),
            Some("The pipes are hot. Something in here takes the warmth.")
        );
    }
}
