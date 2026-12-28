//! Everything in the world with all of its sides, for the view through one's own eyes. Most of it is the same
//! model as in the flat pictures. What those cut open, so that one can look in from above, is whole here.

use std::{collections::HashMap, sync::LazyLock};

use super::{
    Look, all_models, arsenal, halts, hull, models, paint_flat,
    raster::{Model, Seen, Shell},
    tunnel, wilds,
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
    if let Look::Plan(planned) = look {
        return shell_of(planned.look());
    }
    if let Some((picture, origin)) = paint_flat(Seen::FromAbove, look) {
        return Some(Shell::flat(&picture, origin));
    }
    if let Some(shell) = whole(look) {
        return Some(shell);
    }
    let mut shell = MODELS.get(&look)?.shell();
    inset_shutters(look, &mut shell);
    Some(shell)
}

/// Compress the relief of the two working walls to fit their collision tiles.
/// In the view from above, the valves can project in front of the masonry. At
/// eye level a player can stand flush against either face, even mid-stroke.
fn inset_shutters(look: Look, shell: &mut Shell) {
    use stops::{
        Stop,
        arenas::{FURNACE_FACE, SLUICE_FACE},
    };

    let anchor = match look {
        Look::Monument(Stop::Flooded | Stop::Foundry) => 0.,
        Look::Rigging(Stop::Foundry) => FURNACE_FACE,
        Look::Rigging(Stop::Flooded) => SLUICE_FACE,
        _ => return,
    };
    for [_, _, z] in &mut shell.places {
        // Four pixels each way for the wall. Keep the fittings outside that
        // and within the remaining four pixels before the walkway.
        let depth = *z * 16. + anchor;
        let inside = depth.clamp(-4., 4.);
        let inset = inside + (depth - inside) * if depth < 0. { 0.38 } else { 0.14 };
        *z = (inset - anchor) / 16.;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use stops::{
        Stop,
        arenas::{FURNACE_FACE, SLUICE_FACE},
    };

    #[test]
    fn both_the_gate_and_its_surround_fit_the_wall_at_eye_level() {
        for (stop, front) in [(Stop::Foundry, FURNACE_FACE), (Stop::Flooded, SLUICE_FACE)] {
            for (look, y) in [(Look::Monument(stop), 0.), (Look::Rigging(stop), front)] {
                let shell = shell_of(look).expect("a full model");
                let mut extent = 0_f32;
                for [_, _, z] in shell.places {
                    let depth = z * 16. + y;
                    assert!(depth.abs() < 8., "{stop:?} reaches {depth}");
                    extent = extent.max(depth);
                }
                assert!(extent > 4., "hidden inside the masonry");
            }
        }
    }
}
