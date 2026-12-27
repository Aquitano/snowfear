//! The plant is one piece of scenery above the roof and a working pressure vessel below it.

use super::*;
use crate::{art::reactor::Unit, lamps::Spotlight, stops::Hides};

#[derive(Component)]
pub struct Machine(Unit);

const WEST_RAIL: Vec2 = Vec2::new(38.5, 16.);
const EAST_RAIL: Vec2 = Vec2::new(51.5, 6.5);

/// Lower left corner and size in floor cells. The shallow blue storage bays block
/// feet but can be fired over. The exchangers double as cover during the fight.
const PLANT: &[(Unit, i32, i32, i32, i32)] = &[
    (Unit::Turbine, 15, 12, 6, 2),
    (Unit::Exchanger, 37, 5, 3, 3),
    (Unit::Exchanger, 53, 8, 3, 3),
    (Unit::Exchanger, 54, 20, 3, 3),
    (Unit::FuelBay, 38, 21, 4, 2),
    (Unit::FuelBay, 52, 4, 4, 2),
];

pub(super) fn install(
    commands: &mut Commands,
    art: &Art,
    ground: &mut Ground,
    shifted: impl Fn(Vec2) -> Pos,
) {
    let mut place = |unit, at, height| {
        let look = Look::Plant(unit);
        let mut machine = commands.spawn((
            AtStop,
            Machine(unit),
            Pos {
                height,
                ..shifted(at)
            },
            Layer::NearSide,
            art.sprite(look),
            Visibility::Hidden,
        ));
        if unit != Unit::FuelBay {
            machine.insert(Hides(art.bounds(look)));
        }
        match unit {
            Unit::Vessel(_) => {
                machine.insert((
                    crate::stops::Landmark,
                    Soft,
                    Glow::new(BLUE, 260., 0.).lifted(68.).halo(105., 0., 66.),
                ));
            }
            Unit::Gantry(_) => {
                machine.insert((
                    crate::stops::Landmark,
                    Spotlight::default(),
                    Glow::new(Vec3::new(1., 0.58, 0.28), 305., 0.).halo(37., 0., 73.),
                ));
            }
            Unit::Hoist => {
                machine.insert(Nudge(0.7));
            }
            Unit::ControlRods => {
                machine.insert((crate::stops::Landmark, Nudge(0.1)));
            }
            Unit::FuelBay => {
                machine.insert((
                    Soft,
                    Glow::new(BLUE, 74., 0.).lifted(14.).halo(30., 0., 10.),
                ));
            }
            _ => {}
        }
    };
    let mut occupy = |cell, solid| {
        let world = MAP_CORNER + cell;
        ground.outside_blocked.insert(world);
        if solid {
            ground.cover.insert(world);
        }
    };
    for &(unit, x, y, w, h) in PLANT {
        place(
            unit,
            Vec2::new(x as f32 + 0.5 * w as f32, y as f32 + 0.5 * h as f32),
            0.,
        );
        for dx in 0..w {
            for dy in 0..h {
                occupy(IVec2::new(x + dx, y + dy), unit != Unit::FuelBay);
            }
        }
    }
    place(Unit::Vessel(true), VESSEL, 0.);
    place(Unit::ControlRods, VESSEL, 124.);
    place(Unit::Gantry(true), WEST_RAIL, 0.);
    place(Unit::Gantry(false), EAST_RAIL, 0.);
    place(Unit::Hoist, EAST_RAIL, 72.);
    for x in -3..=3 {
        for y in -3..=3 {
            if x * x + y * y <= 12 {
                occupy(VESSEL.as_ivec2() + IVec2::new(x, y), true);
            }
        }
    }
}

pub fn run_machines(
    mut commands: Commands,
    art: Res<Art>,
    own: Res<Own>,
    time: Res<Time>,
    run: Res<Run>,
    mut machines: Query<(
        &Machine,
        &mut Pos,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
        Option<&mut Glow>,
        Option<&mut Spotlight>,
    )>,
    mut until_steam: Local<f32>,
) {
    let inside = run.journey == Journey::Docked(Stop::Station)
        && !own.player.aboard
        && HOUSE.contains(cell_at(own.tile));
    let live = run.is_at_the_core();
    let seconds = time.elapsed_secs();
    let beat = 0.5 + 0.5 * (seconds * 2.7).sin();
    let (colour, power, rods) = match run.station.power {
        Power::Off => (BLUE, 0.65, 0.),
        Power::On(since) => (
            BLUE,
            1.3 + 0.55 * beat,
            (since * 0.55).min(1.) * (13. + beat * 1.5),
        ),
        Power::Gone(since) => {
            let stop = (since * 2.2).min(1.);
            (ALARM, 0.22 + 0.65 * beat, 14. - 38. * stop * stop)
        }
    };
    for (machine, mut at, mut sprite, mut anchor, mut visibility, glow, spot) in &mut machines {
        visibility.set_if_neq(visible_if(inside));
        if let (Unit::Gantry(west), Some(mut spot)) = (machine.0, spot) {
            // The western light inspects the spent fuel bay, the eastern one
            // follows the hoist. The alarm sweeps the two escape lanes.
            let (sweep, reach) = match run.station.power {
                Power::On(t) => ((t * 0.49).sin(), 92.),
                Power::Gone(t) => ((t * 1.6).sin(), 131.),
                Power::Off => (0., 42.),
            };
            spot.axis = if west {
                Vec3::new(reach * 0.67, 45. - 44. * sweep, -73.)
            } else {
                Vec3::new(-29. + sweep * 61., reach, -73.)
            };
            spot.radius = if live { 36. } else { 41. };
        }
        if let Some(mut light) = glow {
            let bay = machine.0 == Unit::FuelBay;
            let overhead = matches!(machine.0, Unit::Gantry(_));
            light.color = if bay {
                BLUE
            } else if overhead && live {
                Vec3::new(1., 0.6, 0.29)
            } else {
                colour
            };
            light.power = if !inside {
                0.
            } else if overhead {
                1.36 * power
            } else if bay {
                0.55
            } else {
                power
            };
            let strength = light.power;
            if let Some(halo) = &mut light.halo {
                halo.power = strength * if overhead { 0.23 } else { 0.42 };
            }
        }
        if !inside {
            continue;
        }
        match machine.0 {
            Unit::Vessel(_) => {
                let colour = sprite.color;
                art.repaint(
                    Look::Plant(Unit::Vessel(live)),
                    colour,
                    &mut sprite,
                    &mut anchor,
                );
            }
            Unit::ControlRods => {
                at.height = 110. + rods;
            }
            Unit::Hoist => {
                let travel = match run.station.power {
                    Power::On(since) => since,
                    _ => 0.,
                };
                // Slow down at the ends. After a trip the brakes lock
                // immediately at the last position on the beam.
                if live {
                    at.tile.x = MAP_CORNER.x as f32 + EAST_RAIL.x + (travel * 0.49).sin() * 4.25;
                }
            }
            _ => {}
        }
    }
    if !inside {
        return;
    }
    *until_steam -= time.delta_secs();
    if *until_steam > 0. {
        return;
    }
    let (origin, height, size) = match run.station.power {
        Power::Off => return,
        Power::On(_) if !HALL.contains(cell_at(own.tile)) => {
            (ENGINE_AT - Vec2::new(0.5, 1.5), 57., 20.)
        }
        Power::On(_) => (VESSEL, 96., 27.),
        Power::Gone(since) if since < 3. => (VESSEL, 48., 68.),
        Power::Gone(_) => return,
    };
    *until_steam = if live { 0.26 } else { 0.08 };
    let turn = (seconds * 7.) as usize;
    let side = if turn.is_multiple_of(2) { -1. } else { 1. };
    let away = Vec2::new(side, -side);
    let at = MAP_CORNER.as_vec2() + origin + away * if origin == VESSEL { 2.2 } else { 0.5 };
    let (mut sprite, anchor) = art.sprite(Look::Puff((turn % 3) as u8));
    sprite.color = if live {
        Color::srgb(0.65, 0.86, 1.)
    } else {
        Color::srgb(1., 0.52, 0.35)
    };
    commands.spawn((
        crate::InRun,
        AtStop,
        sprite,
        anchor,
        Particle {
            drift: away * 0.45,
            rise: 24.,
            gravity: 3.,
            left: 1.65,
        },
        Cloud {
            seconds: 1.65,
            from: Vec2::new(8., 6.),
            to: Vec2::new(size, size * 0.72),
            alpha: 0.5,
        },
        Pos::at(at, height),
        Layer::NearSide,
        Nudge(5.),
    ));
}
