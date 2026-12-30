//! Everything in the world with all of its sides, for the view through one's own eyes. Most of it is the same
//! model as in the flat pictures. What those cut open, so that one can look in from above, is whole here.

mod coach;
mod grove;

use std::{collections::HashMap, sync::LazyLock};

use bevy::prelude::Vec3;

use super::{
    Frozen, Look, all_models, arsenal, city, custodian, halts, hull, ice, models, monuments,
    paint_flat,
    raster::{Model, Seen, Shell},
    station, tunnel, wilds,
};
use crate::{
    stops,
    train::{CARS, Compartment},
};

static MODELS: LazyLock<HashMap<Look, Model>> =
    LazyLock::new(|| all_models().into_iter().collect());

/// Nothing for what is no thing of its own, like smoke and people.
pub fn shell_of(look: Look) -> Option<Shell> {
    if let Look::Plan(planned) = look {
        let mut shell = shell_of(planned.look())?;
        // A plan has no finish yet. Rule it in its own coordinates, so
        // that the outline and hatching turn with the thing being placed.
        let points = || shell.places.iter().copied().map(Vec3::from);
        let low = points().fold(Vec3::MAX, Vec3::min);
        let high = points().fold(Vec3::MIN, Vec3::max);
        let size = (high - low).max(Vec3::splat(0.001));
        for (at, grain) in points().zip(&mut shell.grain) {
            let hatch = match planned.look() {
                Look::Bars(_) => at.z * 16. / super::upgrades::BAR_SPACING + 0.5,
                _ => at.dot(Vec3::new(4., 4., -4.)),
            };
            *grain = ((at - low) / size).extend(hatch).into();
        }
        return Some(shell);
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
        Look::CarShell(car) => coach::fittings(
            models::whole_car(car, car == Compartment::of(CARS - 1)),
            car,
        ),
        Look::HangingLamp => coach::lamp(),
        Look::Stove => coach::stove(),
        Look::Throttle => coach::throttle(),
        Look::Regulator(notch) => coach::regulator(notch),
        Look::RouteTable => coach::table(),
        Look::Workbench => coach::bench(),
        Look::Radiator | Look::HotRadiator => coach::radiator(look == Look::HotRadiator),
        Look::Sickbed => coach::bed(),
        Look::Trolley => coach::trolley(),
        Look::Press => coach::press(),
        Look::Forge => coach::forge(),
        Look::Cactus => coach::cactus(),
        Look::NearSide(car) => coach::windows(car),
        Look::SideDoor => models::side_door(),
        Look::OpenCar {
            number,
            lit,
            has_side,
        } => {
            let hull = hull::open_car(number, lit, has_side, true);
            if has_side { coach::handles(hull) } else { hull }
        }
        Look::ClosedCar { number, lit } => coach::handles(hull::closed_car(number, lit)),
        // Is part of the near side.
        Look::CarLip | Look::LastCarLip => return Some(Shell::default()),
        Look::Gangway => models::whole_gangway(),
        // Whoever walks through it would bump their head from close by.
        Look::SteelDoor {
            along_x,
            is_open,
            is_heavy,
        } => station::door(along_x, is_open, is_heavy, if is_heavy { 3.0 } else { 9.0 }),
        Look::TunnelWall(kind) => tunnel::whole(kind, false),
        Look::TunnelEdge => tunnel::whole(0, true),
        Look::Wall {
            ruin,
            arms,
            kind,
            worn,
        } => halts::whole_wall(ruin, arms, kind, worn),
        Look::Roofs(stop) => stops::roofs(stop)?,
        // Keep the undersides. A model on the line can hang high above the road.
        Look::Freight(part) => return Some(monuments::freight::from_the_road(part)?.suspended()),
        Look::TrafficLight => city::signal(),
        Look::Bollard(land, across) => monuments::cover(land, across, true),
        Look::Street(kind) => monuments::lantern(kind)?,
        Look::Monument(stops::Stop::Halt) => monuments::red_kiln(),
        Look::Custodian(frame, worn, direction) => custodian::model(frame, worn, direction, true),
        Look::Gun(gun) => return Some(arsenal::whole_gun(gun)),
        Look::Tree(seed) => return Some(grove::tree(seed)),
        Look::Frozen(Frozen::Dune { large }) => ice::dune(large, true),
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
    fn logs_pipes_and_wheels_have_distinct_finishes() {
        use crate::art::{MainPart, Part, raster::grain::Finish};
        use stops::{Land, districts::Shelter};

        // Pipe insulation uses the plank pattern. The wheels share the colour of the bark.
        let shows_rings = |look| {
            shell_of(look)
                .expect("a full model")
                .grain
                .iter()
                .any(|face| face[2] == Finish::EndGrain as u8 as f32)
        };
        assert!(shows_rings(Look::Bollard(Land::Woods, true)));
        assert!(!shows_rings(Look::HeatingMain(MainPart::Torn)));
        assert!(!shows_rings(Look::Portal(Part::Span)));
        assert!(!shows_rings(Look::Shelter(Shelter::Shunter, false)));
    }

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
