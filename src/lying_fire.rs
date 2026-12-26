//! A fire in the snow, and somebody beside it whom one knows. The needle climbs there, but it lies: the
//! cold takes more than anywhere else, and whoever walks away is as cold as they really are. The hands,
//! the breath and the ice at the edge of the picture tell the truth, and the flame does not move. It goes
//! out when it is struck, or when a real fire burns beside it.

use bevy::{platform::collections::HashSet, prelude::*};

use crate::{
    arms::swing_reaches,
    art::{Art, Look, figures::Pose},
    body::{Stance, spawn_above},
    cold::Exposure,
    country::hardship,
    effects::{Effects, Say, chunks, speck, spray},
    flare::BurningFlare,
    ground::{Ground, Side, within_reach},
    iso::{Layer, Nudge, Pos, anchor_at},
    lamps::Soft,
    loot::{Chance, drop_loot},
    own::Own,
    player::{Player, direction_index},
    run::{Loot, Run, Toll},
    sound::{By, Cue, CueAt, by},
    stops::AtStop,
    strangers::{Breed, new_stranger, spawn_stranger},
    train::DOOR_Y,
    view::{Glow, Halo},
};

/// From here on it lies to somebody, in tiles, and from here on it stops.
const REACH: f32 = 2.4;
const LEAVES_AT: f32 = 3.2;
/// What the needle seems to win each second, and what the cold takes on top.
const SEEMS: f32 = 7.0;
const TAKES: f32 = 1.4;
/// With less than this left it has had enough, so that there is a way home.
const HAS_ENOUGH: f32 = 24.0;
/// How far from the side door it burns, in tiles.
const FROM_THE_DOOR: std::ops::Range<f32> = 8.0..15.0;
const LUCK: f32 = 0.4;
const RESTS_FOR: u32 = 3;
const FIRST_HARDSHIP: u32 = 2;
/// A real fire so near to it puts it out.
const REAL_FIRE: f32 = 2.6;
const COAL: usize = 3;
const EMBERS: usize = 4;

#[derive(Component)]
pub struct LyingFire;

/// Part of its picture: the wood, the flame and the one beside it.
#[derive(Component)]
pub struct OfTheFire;

/// Looks like the friend of whoever looks, or like themselves.
#[derive(Component)]
pub struct Familiar;

impl Run {
    /// How warm somebody thinks they are, out of 100.
    pub fn felt_share(&self) -> f32 {
        self.warmth_share() + self.me.lie
    }

    /// Whether one burns at the stop that comes into sight.
    fn is_lured(&mut self) -> bool {
        if std::mem::take(&mut self.tries.wants_fire) {
            return true;
        }
        let has_rested = self
            .lured_on
            .is_none_or(|trip| self.trips >= trip + RESTS_FOR);
        hardship(self.trips) >= FIRST_HARDSHIP && has_rested && self.rng.f32() < LUCK
    }
}

/// Lights one somewhere in the open. Returns the tile that it blocks.
pub fn light(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    offset: f32,
    is_open: impl Fn(IVec2) -> bool,
    indoors: &HashSet<IVec2>,
) -> Option<IVec2> {
    if !run.is_lured() {
        return None;
    }
    let door = Vec2::new(5.5, DOOR_Y + 0.5);
    let places: Vec<IVec2> = within_reach(door.as_ivec2(), &is_open)
        .into_iter()
        .filter(|cell| FROM_THE_DOOR.contains(&cell.as_vec2().distance(door)))
        .filter(|cell| !indoors.contains(cell) && has_room(*cell, &is_open))
        .collect();
    let cell = *run.rng.choice(&places)?;
    run.lured_on = Some(run.trips);
    kindle(commands, art, run, cell.as_vec2() + 0.5 + Vec2::Y * offset);
    Some(cell)
}

/// Whether one can walk around it.
pub fn has_room(cell: IVec2, is_open: impl Fn(IVec2) -> bool) -> bool {
    (-1..=1).all(|x| (-1..=1).all(|y| is_open(cell + IVec2::new(x, y))))
}

pub fn kindle(commands: &mut Commands, art: &Art, run: &Run, tile: Vec2) {
    let at = Pos { tile, height: 0.0 };
    commands.spawn((
        crate::InRun,
        AtStop,
        LyingFire,
        at,
        Layer::NearSide,
        art.sprite(Look::Planks),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.62, 0.28),
            radius: 150.0,
            power: 1.7,
            // Every other fire flickers.
            flicker: 0.0,
            lift: 12.0,
            in_train: false,
            halo: Some(Halo {
                radius: 40.0,
                power: 0.6,
                lift: 10.0,
            }),
        },
    ));
    // It is cold at its heart. Without a light of its own the blue there would turn green in the orange.
    commands.spawn((
        crate::InRun,
        AtStop,
        OfTheFire,
        at,
        Layer::NearSide,
        Visibility::default(),
        Soft,
        Glow {
            color: Vec3::new(0.3, 0.75, 1.0),
            radius: 34.0,
            power: 0.9,
            flicker: 0.0,
            lift: 22.0,
            in_train: false,
            halo: None,
        },
    ));
    // Rows of pixels that stand quite still, from the wood up.
    let flame = [
        (9, 6, 4),
        (10, 6, 4),
        (9, 5, 3),
        (7, 4, 2),
        (6, 3, 0),
        (4, 2, 0),
        (3, 0, 0),
        (1, 0, 0),
    ];
    for (row, (outer, inner, heart)) in flame.into_iter().enumerate() {
        let tones = [
            (outer, Color::srgb(2.0, 0.7, 0.16), 0.6),
            (inner, Color::srgb(2.6, 1.7, 0.6), 0.7),
            (heart, Color::srgb(0.12, 0.6, 1.0), 0.8),
        ];
        for (wide, color, nudge) in tones {
            if wide == 0 {
                continue;
            }
            let (in_run, mut sprite, _) = speck(art, color, 1.0);
            let size = Vec2::new(wide as f32, 2.0);
            sprite.custom_size = Some(size);
            // One row stands in the middle of the other, on whole pixels.
            let anchor = anchor_at(Vec2::new((wide / 2) as f32, 0.0), size);
            let at = Pos {
                tile,
                height: 4.0 + 2.0 * row as f32,
            };
            let part = (in_run, AtStop, OfTheFire, at, Layer::NearSide);
            commands.spawn((part, Nudge(nudge), sprite, anchor));
        }
    }
    // Behind the fire, turned to it, with the hands over it.
    let beside = tile + Vec2::new(-0.75, -0.75);
    let facing = direction_index(tile - beside);
    let stance = Stance {
        way: facing,
        facing,
        pose: Pose::Reaches,
        ..Stance::of(run.skin())
    };
    let familiar = commands.spawn((
        crate::InRun,
        AtStop,
        OfTheFire,
        Familiar,
        stance,
        Pos {
            tile: beside,
            height: 0.0,
        },
        Layer::NearSide,
        art.sprite(Look::Dot),
    ));
    let familiar = familiar.id();
    spawn_above(commands, art, familiar);
}

/// For whoever is on turn. The rule about the weather has run before.
pub fn lie(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Player, &Pos, &Exposure)>,
    fires: Query<&Pos, With<LyingFire>>,
) {
    let dt = time.delta_secs().min(0.05);
    let (player, pos, exposure) = *player;
    if dt == 0.0 {
        return;
    }
    let is_lied_to = run.me.lie > 0.0;
    let reach = if is_lied_to { LEAVES_AT } else { REACH };
    let is_near = !player.aboard
        && run.me.fallen.is_none()
        && fires.iter().any(|at| at.tile.distance(pos.tile) < reach);
    if is_near && run.warmth_share() > HAS_ENOUGH {
        run.lose(TAKES * dt, Toll::Cold);
        // The needle climbs over all that the weather takes meanwhile.
        let taken = (TAKES - exposure.per_second.min(0.0)) * 100.0 / run.max_warmth();
        // Only as far as the needle goes.
        let most = 100.0 - run.warmth_share();
        run.me.lie = (run.me.lie + (SEEMS + taken) * dt).min(most);
        return;
    }
    if !is_lied_to {
        return;
    }
    // A step too near to it for a moment is not worth a word.
    if run.me.lie > 6.0 {
        effects.jolt(4.0);
        cues.write(by(Cue::NeedleFalls));
        say.write(Say::new(match is_near {
            true => "Your hands are blue. This fire is cold.",
            false => "It never warmed you.",
        }));
    }
    run.me.lie = 0.0;
}

/// Whoever strikes it or throws real fire beside it. The one who warmed their hands gets up.
pub fn put_out(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut ground: ResMut<Ground>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos)>,
    flares: Query<&Pos, With<BurningFlare>>,
    fires: Query<(Entity, &Pos), With<LyingFire>>,
    parts: Query<(Entity, &Pos, Has<Familiar>), With<OfTheFire>>,
) {
    for (entity, at) in &fires {
        let is_struck = players.iter().any(|(player, from)| {
            !player.aboard
                && player.is_swinging()
                && swing_reaches(from.tile, player.facing, at.tile)
        });
        let is_real = |flare: &Pos| flare.tile.distance(at.tile) < REAL_FIRE;
        if !is_struck && !flares.iter().any(is_real) || !run.is_docked() {
            continue;
        }
        commands.entity(entity).despawn();
        ground.unblock(at.tile.floor().as_ivec2());
        let mut sat_there = at.tile;
        for (part, place, is_familiar) in &parts {
            if is_familiar {
                sat_there = place.tile;
            }
            commands.entity(part).despawn();
        }
        let ice = Color::srgb(0.7, 0.9, 1.0);
        spray(&mut commands, &art, *at, Layer::NearSide, ice, 40);
        chunks(&mut commands, &art, *at, Layer::NearSide, ice, 10);
        effects.jolt(6.0);
        effects.freeze(3);
        cues.write(CueAt {
            cue: Cue::ColdFireBreaks,
            tile: at.tile,
        });
        say.write(Say::new("The flame breaks like glass."));
        let pieces = [vec![Loot::Coal; COAL], vec![Loot::Ember; EMBERS]].concat();
        for loot in pieces {
            let side = Some(Side::Snow);
            drop_loot(&mut commands, &art, &mut chance, loot, at.tile, side);
        }
        let other = new_stranger(Breed::Double, false).hunt_at_once().stare(1.2);
        let entity = spawn_stranger(&mut commands, &art, sat_there, 0.0, other);
        commands.entity(entity).insert(AtStop);
    }
}

/// Everybody sees the next one there, and whoever is alone themselves. Only a picture.
pub fn look_familiar(
    run: Res<Run>,
    own: Res<Own>,
    mut familiar: Query<&mut Stance, With<Familiar>>,
) {
    let after = run.taken().find(|who| *who > own.player.who);
    let next = after.or(run.taken().next()).unwrap_or_default();
    let skin = run.skins()[next].unwrap_or(run.skin());
    for mut stance in &mut familiar {
        if stance.skin != skin {
            stance.skin = skin;
        }
    }
}
