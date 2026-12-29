//! The first building off the platform. Each upper storey stands over an
//! existing wall, rock or vehicle, with room for the original path below it.

use super::{AtStop, Hides, Landmark, MAP_CORNER, Stop};
use crate::{
    art::{Art, Look},
    iso::{Layer, Nudge, Pos, unproject},
    lamps::Soft,
    run::Run,
    sky::daylight,
    view::Glow,
};
use bevy::prelude::*;

struct Front {
    at: Vec2,
    /// Position of the porch lamp on the model, in pixels.
    bulb: Vec3,
    colour: Vec3,
    /// A place from which to look up in the solo tour.
    path: Vec2,
    depth: f32,
}

fn front(stop: Stop) -> Option<Front> {
    use Stop::*;
    let (x, y, depth, bulb, colour, column, row) = match stop {
        // The brickworks and the towns that live off them.
        Halt => (9., 2.5, 3.8, [-18., 16., 65.], [1., 0.53, 0.19], 7, 10),
        ColdStore => (6.5, 6.5, 1.8, [15., 12., 52.], [0.26, 0.83, 1.], 7, 11),
        Yard => (15., 4.5, 3.8, [0., 18., 74.], [1., 0.41, 0.18], 12, 10),
        Signals => (14., 9.5, 3.8, [-8., 13., 47.], [0.33, 1., 0.56], 10, 11),
        Pit => (9.5, 12.5, 2.3, [0., 12., 55.], [1., 0.59, 0.13], 8, 15),
        // The villages and river.
        Village => (7.5, 5.5, 2.35, [0., 15., 48.], [1., 0.55, 0.22], 8, 9),
        Glasshouse => (8.5, 5.5, 2.3, [0., 15., 49.], [0.54, 1., 0.61], 8, 10),
        Timber => (10.5, 4.5, 2.3, [-3., 22., 52.], [1., 0.66, 0.36], 8, 9),
        Lake => (12.5, 8.5, 3.4, [0., 12., 52.], [0.32, 0.91, 1.], 10, 12),
        // The supply line through the Waste.
        Camp => (4.5, 5.5, 2.4, [0., 12., 48.], [1., 0.48, 0.17], 5, 10),
        Post => (11.5, 7.5, 0.45, [0., 13., 61.], [1., 0.75, 0.28], 9, 12),
        Express => (13., 6.5, 2.85, [0., 11., 52.], [0.94, 0.42, 0.16], 6, 11),
        // The town at the end of the line.
        Parking => (6.5, 5.5, 2.4, [0., 14., 51.], [0.15, 0.79, 1.], 7, 11),
        Boulevard => (7.5, 4.5, 3.4, [0., 23., 49.], [1., 0.58, 0.16], 8, 10),
        TowerBlock => (12., 6.5, 1.85, [0., 13., 47.], [1., 0.6, 0.32], 9, 10),
        // The expedition over the ice.
        IceShelf => (13.5, 11.5, 0.4, [-9., 13., 55.], [0.29, 0.72, 1.], 9, 13),
        Caravan => (14.5, 9.5, 0.4, [-19., 17., 44.], [1., 0.47, 0.22], 11, 13),
        DrillCamp => (12.5, 4.5, 2.3, [0., 16., 48.], [0.53, 0.8, 1.], 10, 9),
        // Offices of the Institute.
        Laboratory => (14., 11.5, 3.5, [0., 17., 48.], [0.74, 0.45, 1.], 11, 15),
        Array => (8., 12.5, 3.4, [0., 12., 49.], [0.36, 0.94, 0.86], 7, 15),
        Ward => (11.5, 12.5, 1.8, [0., 14., 49.], [0.58, 0.78, 1.], 9, 16),
        _ => return None,
    };
    Some(Front {
        at: MAP_CORNER.as_vec2() + Vec2::new(x, y),
        bulb: Vec3::from_array(bulb),
        colour: Vec3::from_array(colour),
        path: (MAP_CORNER + IVec2::new(column, row)).as_vec2() + 0.5,
        depth,
    })
}

pub fn entrance(stop: Stop) -> Option<(Vec2, Vec2)> {
    front(stop).map(|site| (site.path, site.at))
}

pub fn look_up(stop: Stop, at: Vec2, touring: bool) -> Vec2 {
    let Some(site) = front(stop) else {
        return Vec2::ZERO;
    };
    let delta = site.at - at;
    let near = ((14. - delta.length()) / 6.).clamp(0., 1.);
    let height = if touring { 72. } else { 31. };
    unproject(Vec2::new((delta.x - delta.y) * 4., height) * near, 0.)
}

#[derive(Component)]
pub struct Porch {
    colour: Vec3,
    /// One porch light stays on. It draws more power after the switch.
    lit: f32,
}

pub(super) fn install(commands: &mut Commands, art: &Art, stop: Stop, offset: f32) {
    let Some(site) = front(stop) else { return };
    let at = site.at + Vec2::Y * offset;
    let look = Look::Frontage(stop);
    commands.spawn((
        AtStop,
        Landmark,
        Hides(art.bounds(look)),
        Pos::at(at, 0.),
        Layer::NearSide,
        Nudge(site.depth),
        art.sprite(look),
    ));
    commands.spawn((
        AtStop,
        Porch {
            colour: site.colour,
            lit: 0.,
        },
        Pos::at(at + site.bulb.truncate() / 16., site.bulb.z),
        Soft,
        Visibility::default(),
        Glow::new(site.colour, 171., 1.15)
            .flickers(0.055)
            .halo(20., 0.36, 0.),
    ));
}

pub fn show(run: Res<Run>, time: Res<Time>, mut lights: Query<(&mut Porch, &mut Glow)>) {
    let night = 1. - daylight(run.hour);
    let lamp = if run.expedition.active { 1. } else { 0. };
    let dt = time.delta_secs().min(0.1);
    for (mut porch, mut light) in &mut lights {
        porch.lit += (lamp - porch.lit) * (1. - (-3. * dt).exp());
        light.color = porch
            .colour
            .lerp(Vec3::new(1., 0.87, 0.58), 0.26 * porch.lit);
        light.radius = 155. + 48. * porch.lit;
        light.power = 1.08 + 0.49 * night + 0.56 * porch.lit;
        if let Some(ref mut halo) = light.halo {
            halo.power = 0.23 + 0.18 * night + 0.1 * porch.lit;
        }
    }
}
