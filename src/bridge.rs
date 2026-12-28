//! The bridge on the way to the plant. It carries the train over, and then nobody any more.

use bevy::prelude::*;

use crate::{
    art::{
        Art, Look,
        bridge::{DECK, GORGE},
    },
    effects::{Effects, Say, chunks, ring},
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    player::Player,
    sound::{Cue, CueAt},
    train::{CARS, car_start},
    view::Outlook,
};

/// Tiles behind the last car at which it gives way.
const GIVES_WAY_AT: f32 = 4.0;
/// Seconds from one piece to the next, and until the last of them is out of sight.
const NEXT_FALLS: f32 = 0.28;
const FALLS_FOR: f32 = 1.3;
const GRAVITY: f32 = 260.0;
/// Seconds that one looks back at it.
const LOOKS_BACK: f32 = 3.6;
/// Behind this place nobody sees the gorge any more.
const GONE: f32 = 80.0;
const PIECES: usize = (GORGE.y / DECK) as usize;
const TRACK_MIDDLE: f32 = 2.0;

/// Moves along with the land.
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    /// Its near end, which the train reaches first.
    pub y: f32,
    /// Seconds since it has given way.
    falling: Option<f32>,
}

impl Bridge {
    pub fn ahead(y: f32) -> Self {
        Self { y, falling: None }
    }

    /// Whether the gorge lies at this place along the line, or close to it.
    pub fn is_at(&self, y: f32) -> bool {
        (self.y - GORGE.y - 6.0..self.y + 6.0).contains(&y)
    }

    /// Seconds that a piece has been falling, counted from the end that the train has left first.
    fn falls_for(&self, piece: usize) -> f32 {
        self.falling
            .map_or(0.0, |since| (since - piece as f32 * NEXT_FALLS).max(0.0))
    }
}

/// Part of it, this many tiles and pieces from its near end.
#[derive(Component)]
pub struct OfBridge {
    from_end: f32,
    piece: Option<usize>,
}

pub fn cross(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut motion: ResMut<Motion>,
    mut effects: ResMut<Effects>,
    mut outlook: ResMut<Outlook>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<&Player>,
) {
    let moved = motion.moved;
    let Some(bridge) = &mut motion.bridge else {
        return;
    };
    bridge.y += moved;
    let end = car_start(CARS);
    let middle = Vec2::new(TRACK_MIDDLE, bridge.y - GORGE.y / 2.0);
    let piece_at = |bridge: &Bridge, piece: usize| {
        let y = bridge.y - (piece as f32 + 0.5) * DECK;
        Pos::new(TRACK_MIDDLE, y, 0.0)
    };
    let Some(before) = bridge.falling else {
        if bridge.y - GORGE.y > end + GIVES_WAY_AT {
            bridge.falling = Some(0.0);
            cues.write(Cue::Lurch.at(piece_at(bridge, 0).tile));
            effects.jolt(5.0);
            say.write(Say::new("The bridge comes down behind you."));
            if !players.iter().any(|player| player.is_threatened) {
                outlook.0 = Some(middle);
            }
        }
        return;
    };
    let now = before + time.delta_secs();
    bridge.falling = Some(now);
    let passes = |at: f32| before <= at && now > at;
    for piece in 0..PIECES {
        if !passes(piece as f32 * NEXT_FALLS) {
            continue;
        }
        let at = piece_at(bridge, piece);
        let iron = Color::srgb(0.42, 0.4, 0.38);
        chunks(&mut commands, &art, at, Layer::NearSide, iron, 9);
        let dust = Color::srgb(0.75, 0.78, 0.84);
        ring(&mut commands, &art, at, Layer::NearSide, dust, 4.0);
        effects.jolt(4.0);
        let cue = if piece % 2 == 0 {
            Cue::Boom
        } else {
            Cue::Breaks
        };
        cues.write(cue.at(at.tile));
    }
    if outlook.0.is_some() {
        outlook.0 = (now < LOOKS_BACK).then_some(middle);
    }
    if bridge.y - GORGE.y > GONE {
        motion.bridge = None;
    }
}

/// Puts it there when it comes, moves it along, and lets it fall.
pub fn show(
    mut commands: Commands,
    art: Res<Art>,
    motion: Res<Motion>,
    mut parts: Query<(Entity, &OfBridge, &mut Pos, &mut Sprite)>,
) {
    let Some(bridge) = motion.bridge else {
        for (entity, ..) in &parts {
            commands.entity(entity).despawn();
        }
        return;
    };
    if parts.is_empty() {
        let mut put = |look: Look, x: f32, from_end: f32, piece, layer: Layer, nudge: f32| {
            commands.spawn((
                crate::InRun,
                OfBridge { from_end, piece },
                Pos::new(x, bridge.y - from_end, 0.0),
                layer,
                Nudge(nudge),
                art.sprite(look),
            ));
        };
        let corner = TRACK_MIDDLE - GORGE.x / 2.0;
        // Over the track, which goes on under it.
        put(Look::Gorge, corner, GORGE.y, None, Layer::Ground, 80.0);
        for piece in 0..PIECES {
            let middle = (piece as f32 + 0.5) * DECK;
            let which = Some(piece);
            put(
                Look::BridgeDeck,
                TRACK_MIDDLE,
                middle,
                which,
                Layer::Ground,
                45.0,
            );
            put(
                Look::BridgeGirder,
                -1.3,
                middle,
                which,
                Layer::FarSide,
                -4.0,
            );
        }
    }
    for (_, part, mut pos, mut sprite) in &mut parts {
        pos.tile.y = bridge.y - part.from_end;
        let falls_for = part.piece.map_or(0.0, |piece| bridge.falls_for(piece));
        if falls_for > 0.0 {
            pos.height = -GRAVITY * falls_for * falls_for / 2.0;
            let left = 1.0 - falls_for / FALLS_FOR;
            sprite
                .color
                .set_alpha((left.clamp(0.0, 1.0) * 8.0).ceil() / 8.0);
        }
    }
}
