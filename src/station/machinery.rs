//! The plant is one piece of scenery above the roof and a working pressure vessel below it.

use super::*;
use crate::{
    art::reactor::Unit,
    bosses::{self, Bout},
    lamps::Spotlight,
    stops::Hides,
};

#[derive(Component)]
pub struct Machine(Unit);

/// Burns blue over a tank while this pump sends water through it.
#[derive(Component)]
pub struct Coolant(usize);

const WEST_RAIL: Vec2 = Vec2::new(38.5, 16.);
const EAST_RAIL: Vec2 = Vec2::new(51.5, 6.5);
const TRACK: f32 = 4.5;
const CLEARANCE: f32 = 52.;

/// The keeper waits at the wall on a telescopic loading arm. It only
/// becomes a creature once it touches down. Releasing E backs the trolley
/// out of the way. After the trip the empty coupling pulls straight up.
struct Loader {
    point: Vec2,
    lift: f32,
    engaged: f32,
}

impl Loader {
    fn new(power: Power, held: f32) -> Self {
        let ease = |q: f32| {
            let q = q.clamp(0., 1.);
            q * q * (3. - 2. * q)
        };
        let (along, up, engaged) = match power {
            Power::Gone(t) => (0., ease(t * 1.65), 0.),
            _ => (
                1. - ease(held / 0.59),
                1. - ease((held - 0.34) / 0.66),
                held,
            ),
        };
        Self {
            point: tile_of(GUARDIAN_AT) + Vec2::X * (TRACK * along),
            lift: CLEARANCE * up,
            engaged,
        }
    }

    /// It has come for the machine, and holds it so high over this place.
    fn holding(at: Pos) -> Self {
        Self {
            point: at.tile,
            lift: at.height,
            engaged: 1.,
        }
    }

    fn at(&self, unit: Unit) -> Option<Pos> {
        if unit == Unit::Bridge {
            let middle = self.point + Vec2::X * (TRACK * 0.5);
            return Some(Pos::at(middle, 148.));
        }
        let height = match unit {
            Unit::Carriage => 110.,
            Unit::Ram => 84. + self.lift * 0.5,
            Unit::Coupling => 58. + self.lift,
            Unit::Folded => self.lift,
            _ => return None,
        };
        Some(Pos::at(self.point, height))
    }
}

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
    let mut pumps = 0;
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
            Unit::Folded => {
                machine.insert((
                    crate::stops::Landmark,
                    Soft,
                    Glow::new(ALARM, 108., 0.).lifted(38.).halo(23., 0., 38.),
                ));
            }
            Unit::Bridge => {
                machine.insert((crate::stops::Landmark, Nudge(TRACK * 0.5 + 0.15)));
            }
            Unit::Carriage => {
                machine.insert((
                    Nudge(0.4),
                    Soft,
                    Glow::new(Vec3::new(1., 0.6, 0.29), 91., 0.)
                        .lifted(38.)
                        .halo(24., 0., 33.),
                ));
            }
            Unit::Ram => {
                machine.insert(Nudge(0.2));
            }
            Unit::Coupling => {
                machine.insert(Nudge(0.1));
            }
            Unit::Hoist => {
                machine.insert(Nudge(0.7));
            }
            Unit::ControlRods => {
                machine.insert((crate::stops::Landmark, Nudge(0.1)));
            }
            Unit::Exchanger if pumps < PUMPS.len() => {
                let light = Glow::new(BLUE, 120., 0.).lifted(60.).halo(40., 0., 84.);
                machine.insert((Coolant(pumps), Soft, light));
                pumps += 1;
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
    let landing = GUARDIAN_AT.as_vec2() + 0.5;
    place(Unit::Bridge, landing + Vec2::X * (TRACK * 0.5), 148.);
    let parked = Loader::new(Power::Off, 0.);
    for unit in [Unit::Carriage, Unit::Ram, Unit::Coupling, Unit::Folded] {
        let pos = parked.at(unit).unwrap();
        place(unit, pos.tile - MAP_CORNER.as_vec2(), pos.height);
    }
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
        Option<&Coolant>,
    )>,
    fight: Query<(&Bout, &Pos), (With<Stranger>, Without<Machine>)>,
    targets: Query<&Target, Allow<Away>>,
    mut progress: Local<f32>,
    mut point: Local<Option<Vec2>>,
    mut until_steam: Local<f32>,
) {
    let inside = run.journey == Journey::Docked(Stop::Station)
        && !own.player.aboard
        && HOUSE.contains(cell_at(own.tile));
    let live = run.is_at_the_core();
    let extracting = targets
        .iter()
        .filter(|target| target.action == Some(Action::Works(Works::Core)))
        .map(|target| target.held)
        .fold(0., f32::max);
    *progress = if !live || !inside {
        0.
    } else {
        extracting.max(*progress - time.delta_secs() * 0.89)
    };
    let mut loader = Loader::new(run.station.power, *progress);
    let fight = fight.iter().next().filter(|_| !live);
    if let Some((_, at)) = fight.filter(|(bout, _)| bosses::hangs(bout)) {
        loader = Loader::holding(*at);
    }
    // On its rails it is fast, but it does not jump.
    let from = point.filter(|_| !live).unwrap_or(loader.point);
    let far = 26. * time.delta_secs();
    loader.point = from + (loader.point - from).clamp_length_max(far);
    *point = Some(loader.point);
    let melts = fight.is_some_and(|(bout, _)| bosses::melts(bout));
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
            // In the end the vessel glows through, and its rods shake.
            let glow = if melts {
                1.5 + 0.9 * beat
            } else {
                0.22 + 0.65 * beat
            };
            let shake = if melts {
                (seconds * 43.).sin() * 1.6
            } else {
                0.
            };
            (ALARM, glow, 14. - 38. * stop * stop + shake)
        }
    };
    for (machine, mut at, mut sprite, mut anchor, mut visibility, glow, spot, coolant) in
        &mut machines
    {
        let folded = machine.0 == Unit::Folded;
        visibility.set_if_neq(visible_if(inside && (!folded || live)));
        if inside && let Some(place) = loader.at(machine.0) {
            if at.tile != place.tile {
                at.tile = place.tile;
            }
            if at.height != place.height {
                at.height = place.height;
            }
        }
        if folded {
            if let Some(mut light) = glow {
                light.power = if inside && live {
                    0.22 + loader.engaged * 1.65
                } else {
                    0.
                };
                if let Some(halo) = &mut light.halo {
                    halo.power = if inside && live {
                        loader.engaged * 0.75
                    } else {
                        0.
                    };
                }
            }
            continue;
        }
        if let Some(pump) = coolant {
            if let Some(mut light) = glow {
                let runs = inside && run.station.pumps[pump.0];
                let power = if runs { 1.1 + 0.2 * beat } else { 0. };
                light.power = power;
                if let Some(halo) = &mut light.halo {
                    halo.power = power * 0.5;
                }
            }
            continue;
        }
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
            let carriage = machine.0 == Unit::Carriage;
            light.color = if bay {
                BLUE
            } else if (overhead || carriage) && live {
                Vec3::new(1., 0.6, 0.29)
            } else {
                colour
            };
            light.power = if !inside {
                0.
            } else if carriage {
                0.65 + loader.engaged * 0.85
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
        Power::Gone(since) if since < 3. || melts => (VESSEL, 48., 68.),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loader_reaches_the_spawn_tile_before_it_detaches() {
        let landing = tile_of(GUARDIAN_AT);
        for i in 0..=120 {
            let time = i as f32 / 120.;
            for power in [Power::On(time), Power::Gone(time)] {
                let loader = Loader::new(power, time);
                let body = loader.at(Unit::Folded).unwrap();
                let coupling = loader.at(Unit::Coupling).unwrap();
                let ram = loader.at(Unit::Ram).unwrap();
                let carriage = loader.at(Unit::Carriage).unwrap();
                assert!((0. ..=CLEARANCE).contains(&body.height));
                assert_eq!(body.tile, carriage.tile);
                assert!((coupling.height - body.height - 58.).abs() < 0.001);
                assert!(coupling.height <= ram.height && coupling.height + 37. > ram.height);
                assert!(ram.height <= carriage.height && ram.height + 37. > carriage.height);
                assert!(HALL.contains(cell_at(body.tile)));
                if matches!(power, Power::Gone(_)) || time > 0.6 {
                    assert_eq!(body.tile, landing);
                }
            }
        }
        let release = Loader::new(Power::On(10.), 1.).at(Unit::Folded).unwrap();
        assert_eq!((release.tile, release.height), (landing, 0.));
        assert_eq!(Loader::new(Power::Gone(1.), 0.).lift, CLEARANCE);
    }
}
