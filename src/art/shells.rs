//! Everything in the world with all of its sides, for the view through one's own eyes. Most of it is the same
//! model as in the flat pictures. What those cut open, so that one can look in from above, is whole here.

use std::{collections::HashMap, sync::LazyLock};

use bevy::prelude::*;

use super::{
    Look, all_models, arsenal, halts, hull, models, paint_snow, paint_track,
    raster::{Model, Seen, Shell},
    spots, tunnel, wilds,
};
use crate::{
    art::WallKind,
    stops,
    train::{CARS, Compartment},
};

static MODELS: LazyLock<HashMap<Look, Model>> =
    LazyLock::new(|| all_models().into_iter().collect());

/// Nothing for what is no thing of its own, like smoke and people.
pub fn shell_of(look: Look) -> Option<Shell> {
    let flat = |(picture, origin): (Image, Vec2)| Shell::flat(&picture, origin);
    Some(match look {
        Look::Snowfield(land, kind) => flat(paint_snow(Seen::FromAbove, land, kind)),
        Look::Track => flat(paint_track(Seen::FromAbove)),
        Look::Platform => flat(stops::paint_platform(Seen::FromAbove)),
        Look::StopGround(stop) => flat(stops::paint_ground(Seen::FromAbove, stop)),
        Look::RoofPiece(piece) => flat(crate::station::paint_roof(Seen::FromAbove, piece)),
        Look::IceCrack(stage) => flat(spots::ice_crack(Seen::FromAbove, stage)),
        Look::IceHole => flat(spots::ice_hole(Seen::FromAbove)),
        Look::Plan(planned) => return shell_of(planned.look()),
        _ => return whole(look).or_else(|| Some(MODELS.get(&look)?.shell())),
    })
}

/// What the flat pictures leave out.
fn whole(look: Look) -> Option<Shell> {
    let model = match look {
        Look::CarShell(car) => models::whole_car(car, car == Compartment::of(CARS - 1)),
        Look::NearSide(car) => models::near_side(car),
        Look::SideDoor => models::side_door(),
        Look::OpenCar {
            number,
            lit,
            has_side,
        } => hull::open_car(number, lit, has_side),
        // Is part of the near side.
        Look::CarLip | Look::LastCarLip => return Some(Shell::default()),
        Look::Gangway => models::whole_gangway(),
        Look::TunnelWall(kind) => tunnel::whole(kind, false),
        Look::TunnelEdge => tunnel::whole(0, true),
        Look::Wall {
            ruin,
            arms,
            kind: WallKind::Low,
            worn,
        } => {
            let is_straight = matches!(arms, 3 | 12);
            let kind = match is_straight && worn == 1 {
                true => WallKind::Window,
                false => WallKind::Plain,
            };
            halts::wall(ruin, arms, kind, worn)
        }
        Look::Roofs(stop) => stops::roofs(stop)?,
        Look::Gun(gun) => arsenal::whole_gun(gun),
        Look::Vehicle => wilds::whole_vehicle(),
        _ => return None,
    };
    Some(model.shell())
}
