//! Things that stand in the land without being part of the game, alone or put together from pieces.

use bevy::prelude::*;

use crate::{
    art::{
        BLOCK_BAY, BLOCK_HALF, BLOCK_STOREY, BRIDGE_LEG, CONTAINER_HALF, Look, PORTAL_LEG, Part,
        TUNNEL_HALF, TUNNEL_PIECE,
        institute::{LAMP, Piece},
    },
    iso::{Layer, Pos},
    view::Glow,
};

const TRACK_MIDDLE: f32 = 2.0;

pub struct Thing {
    pub look: Look,
    pub at: Pos,
    pub layer: Layer,
    pub nudge: f32,
    pub glow: Option<Glow>,
    /// Hangs over the track, or holds something up that does.
    pub crosses: bool,
}

impl Thing {
    pub fn new(look: Look, x: f32, y: f32) -> Self {
        Self {
            look,
            at: Pos::new(x, y, 0.0),
            layer: if x > 0.0 {
                Layer::NearSide
            } else {
                Layer::FarSide
            },
            nudge: 0.0,
            glow: None,
            crosses: false,
        }
    }

    /// Something on the outside of a building, drawn right after it.
    fn on(building: Vec2, look: Look, at: Pos) -> Self {
        Self {
            at,
            nudge: building.element_sum() + 0.5 - at.tile.element_sum(),
            ..Self::new(look, building.x, building.y)
        }
    }
}

pub fn container(paint: u8, x: f32, y: f32) -> [Thing; 2] {
    let half = CONTAINER_HALF / 16.0;
    [(false, -half), (true, half)].map(|(front, from_middle)| {
        Thing::new(Look::Container { paint, front }, x, y + from_middle)
    })
}

/// Wire around something that belongs to the institute, with a lamp that still warns of it.
pub fn warning_fence(x: f32, y: f32) -> Thing {
    let lamp = Glow::new(Vec3::new(1.0, 0.2, 0.12), 54.0, 0.6)
        .flickers(0.5)
        .lifted(8.0)
        .halo(20.0, 0.6, LAMP);
    Thing {
        glow: Some(lamp),
        ..Thing::new(Look::Institute(Piece::Fence), x, y)
    }
}

fn crossing(look: fn(Part) -> Look, leg: f32, y: f32) -> [Thing; 3] {
    let leg = leg / 16.0;
    [
        (Part::FarLeg, -leg, 0.0),
        (Part::NearLeg, leg, 0.0),
        // Nothing reaches higher, so this is in front of everything it covers.
        (Part::Span, 0.0, 30.0),
    ]
    .map(|(part, from_middle, nudge)| Thing {
        nudge,
        crosses: true,
        ..Thing::new(look(part), TRACK_MIDDLE + from_middle, y)
    })
}

pub fn portal(y: f32) -> [Thing; 3] {
    crossing(Look::Portal, PORTAL_LEG, y)
}

pub fn coal_bridge(y: f32) -> [Thing; 3] {
    crossing(Look::CoalBridge, BRIDGE_LEG, y)
}

/// A mountain with the track through it, cut open like the cars. Its mouth is at y = 0 and faces the
/// train that comes from larger y.
pub fn tunnel(length: f32) -> Vec<Thing> {
    let pieces = (length / TUNNEL_PIECE) as i32;
    let far = TRACK_MIDDLE - TUNNEL_HALF;
    let near = TRACK_MIDDLE + TUNNEL_HALF;
    let mut things = Vec::new();
    for piece in 0..pieces {
        let y = -(piece as f32 + 0.5) * TUNNEL_PIECE;
        things.push(Thing::new(Look::TunnelWall(piece as u8 % 2), far, y));
        things.push(Thing::new(Look::TunnelEdge, near, y));
    }
    for y in [0.0, -length] {
        things.extend(
            [
                (Part::FarLeg, far, 0.6),
                (Part::NearLeg, near, 0.6),
                (Part::Span, TRACK_MIDDLE, 34.0),
            ]
            .map(|(part, x, nudge)| Thing {
                nudge,
                ..Thing::new(Look::TunnelMouth(part), x, y)
            }),
        );
    }
    things
}

/// A housing block with its end towards the viewer and its number on it.
pub fn numbered_block(number: u8, at: Vec2) -> [Thing; 3] {
    let end = at + Vec2::new(0.0, BLOCK_HALF[1] + 2.0) / 16.0;
    let digit = |digit: u8, x: f32| {
        let place = Pos::new(end.x + x / 16.0, end.y, 52.0);
        Thing::on(at, Look::Digit(digit), place)
    };
    [
        Thing::new(Look::HousingBlock { open: false }, at.x, at.y),
        digit(number / 10, -17.0),
        digit(number % 10, 2.0),
    ]
}

/// A window on the long side of a housing block, with the light left on.
pub fn lit_window(block: Vec2, bay: i32, storey: i32) -> Thing {
    let place = Pos::new(
        block.x + (BLOCK_HALF[0] + 0.5) / 16.0,
        block.y + (bay as f32 + 0.25) * BLOCK_BAY / 16.0,
        (storey as f32 + 0.33) * BLOCK_STOREY,
    );
    Thing {
        glow: Some(lonely_light(6.0)),
        ..Thing::on(block, Look::LitWindow, place)
    }
}

/// A light far off that nobody tends.
pub fn lonely_light(lift: f32) -> Glow {
    Glow::new(Vec3::new(1.0, 0.68, 0.36), 46.0, 0.5)
        .flickers(0.05)
        .lifted(lift)
        .halo(18.0, 0.4, lift)
}
