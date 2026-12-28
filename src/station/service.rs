//! The first three rooms can be explored in any order after ignition.
//! Keep the switchgear attached to the walls, off both paths through the plant.

use super::*;
use crate::{
    art::reactor::Unit,
    lamps::Spotlight,
    stops::{Hides, Landmark},
};

#[derive(Component)]
pub struct Circuit(Unit);

#[derive(Component, Clone, Copy)]
pub enum Pilot {
    Dispatch,
    Gate,
    Switchboard,
    Furnace,
    Filters,
    Intake,
}

const BOARD: Vec2 = Vec2::new(18., 11.5);
const FILTERS: Vec2 = Vec2::new(20., 2.5);
const INTAKE: Vec2 = Vec2::new(56.5, 25.5);

pub(super) fn install(commands: &mut Commands, art: &Art, shifted: impl Fn(Vec2) -> Pos) {
    let dispatch = Vec2::new(6.5, 5.5);
    let gate = Door::Gate.cell().as_vec2() + 0.5;
    let mut mount = |unit: Unit, point: Vec2, z: f32, depth: f32, exterior: bool| {
        let look = Look::Plant(unit);
        let at = Pos {
            height: z,
            ..shifted(point)
        };
        let mut part =
            commands.spawn((AtStop, at, Nudge(depth), Layer::NearSide, art.sprite(look)));
        if exterior {
            part.insert(Roof);
        } else {
            part.insert((Circuit(unit), Visibility::Hidden));
        }
        // The high walk sorts above the snow on all the adjoining roof
        // tiles, while the two posts sort separately at the player's feet.
        if unit != Unit::Airlock {
            part.insert((Landmark, Hides(art.bounds(look))));
        }
    };
    mount(Unit::Dispatch, dispatch, 0., 0.9, true);
    mount(Unit::Airlock, gate, 0., 12., true);
    for side in [-1., 1.] {
        mount(
            Unit::GatePost,
            gate + Vec2::X * (side * 2.33),
            0.,
            0.6,
            true,
        );
    }
    mount(Unit::Switchboard(0), BOARD, 0., 0.8, false);
    mount(Unit::Filters(false), FILTERS, 0., 1.15, false);
    mount(Unit::Intake(false), INTAKE, 0., 0.9, false);
    mount(
        Unit::Fan {
            frame: 0,
            intake: true,
        },
        INTAKE + Vec2::Y * 0.75,
        34.,
        0.3,
        false,
    );
    mount(
        Unit::Fan {
            frame: 0,
            intake: false,
        },
        Vec2::new(18. + 42. / 16., 13.),
        22.,
        0.1,
        false,
    );
    for (pilot, point, z, radius, halo) in [
        (
            Pilot::Dispatch,
            dispatch + Vec2::new(-0.7, 1.1),
            34.,
            105.,
            24.,
        ),
        (Pilot::Gate, gate + Vec2::new(2.1, 1.25), 48., 144., 27.),
        (Pilot::Gate, gate + Vec2::new(-2.1, 1.25), 48., 144., 27.),
        (Pilot::Switchboard, BOARD + Vec2::Y, 60., 134., 38.),
        (
            Pilot::Furnace,
            ENGINE_AT + Vec2::new(-0.35, 0.64),
            14.,
            87.,
            19.,
        ),
        (Pilot::Filters, FILTERS + Vec2::Y, 44., 136., 51.),
        (Pilot::Intake, INTAKE + Vec2::Y, 34., 138., 46.),
    ] {
        let mut light = commands.spawn((
            AtStop,
            shifted(point),
            Layer::NearSide,
            pilot,
            Visibility::default(),
            Soft,
            Glow::new(BACKUP, radius, 0.).lifted(z).halo(halo, 0., z),
        ));
        if let Pilot::Gate = pilot {
            light.insert(Spotlight {
                axis: Vec3::new(0., 25., -48.),
                radius: 30.,
            });
        }
    }
}

fn running(station: &Station) -> bool {
    matches!(station.power, Power::On(_))
}

fn picture(unit: Unit, station: &Station, seconds: f32) -> Unit {
    let alive = running(station);
    match unit {
        Unit::Switchboard(_) => Unit::Switchboard(match station.power {
            Power::Off => station.coal.min(TAKES_COAL - 1),
            Power::On(_) => TAKES_COAL,
            Power::Gone(_) => 0,
        }),
        Unit::Filters(_) => Unit::Filters(alive && station.pumps[0]),
        Unit::Intake(_) => Unit::Intake(alive && station.pumps[1]),
        Unit::Fan { intake, .. } => {
            // Ease the drive up to speed. Eight poses per blade, so
            // neither end can appear to spin backwards at low frame rates.
            let turns = match station.power {
                Power::On(_) if intake && station.pumps[1] => seconds * 10.,
                Power::On(since) if !intake => {
                    let rise = since.min(0.8);
                    // Integrate a linear ramp from rest to twelve frames per second.
                    (rise * rise / 1.6 + (since - rise)) * 12.
                }
                _ => 0.,
            };
            Unit::Fan {
                frame: (turns as u32 % 8) as u8,
                intake,
            }
        }
        _ => unit,
    }
}

impl Pilot {
    fn state(self, station: &Station, inside: bool, t: f32) -> (Vec3, f32) {
        let on = running(station);
        let hum = 0.5 + 0.5 * (t * 3.).sin();
        let charge = f32::from(station.coal) / f32::from(TAKES_COAL);
        match self {
            Self::Dispatch if !inside => (BACKUP, if station.has_wheel { 0.33 } else { 1.35 }),
            Self::Gate if !inside => (
                Vec3::new(0.61, 0.83, 1.),
                if station.has_wheel { 2.25 } else { 1.25 },
            ),
            Self::Dispatch | Self::Gate => (BACKUP, 0.),
            _ if !inside => (BACKUP, 0.),
            _ if matches!(station.power, Power::Gone(_)) => (ALARM, 0.13 + 0.45 * hum),
            Self::Switchboard if on => (Vec3::new(0.5, 0.9, 1.), 1.42),
            Self::Switchboard => (BACKUP, 0.12 + charge * 0.84),
            Self::Furnace if on => (Vec3::new(1., 0.33, 0.09), 1. + 0.16 * hum),
            Self::Furnace => (Vec3::new(1., 0.28, 0.05), charge * (1.15 + hum * 0.32)),
            Self::Filters if on && station.pumps[0] => {
                (Vec3::new(0.15, 1., 0.69), 1.34 + 0.26 * hum)
            }
            Self::Intake if on && station.pumps[1] => {
                (Vec3::new(0.17, 0.66, 1.), 1.62 + 0.24 * hum)
            }
            Self::Filters | Self::Intake => (BACKUP, if on { 0.41 } else { 0.05 }),
        }
    }
}

pub fn show(
    run: Res<Run>,
    own: Res<Own>,
    time: Res<Time>,
    art: Res<Art>,
    mut circuits: Query<(&Circuit, &mut Visibility, &mut Sprite, &mut Anchor)>,
    mut pilots: Query<(&Pilot, &mut Glow)>,
) {
    let docked = run.journey == Journey::Docked(Stop::Station);
    let inside = docked && !own.player.aboard && HOUSE.contains(cell_at(own.tile));
    let seconds = time.elapsed_secs();
    for (piece, mut visibility, mut sprite, mut anchor) in &mut circuits {
        visibility.set_if_neq(visible_if(inside));
        if inside {
            let unit = picture(piece.0, &run.station, seconds);
            let colour = sprite.color;
            art.repaint(Look::Plant(unit), colour, &mut sprite, &mut anchor);
        }
    }
    for (pilot, mut light) in &mut pilots {
        let (colour, power) = pilot.state(&run.station, inside, seconds);
        light.color = colour;
        light.power = if docked { power } else { 0. };
        if let Some(halo) = &mut light.halo {
            halo.power = if docked { power * 0.32 } else { 0. };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_contacts_start_the_rotor_and_the_intake_has_its_own_circuit() {
        let mut station = Station::default();
        let fan = |frame, intake| Unit::Fan { frame, intake };
        let board = Unit::Switchboard(0);
        for n in 0..TAKES_COAL {
            station.coal = n;
            assert_eq!(picture(board, &station, 0.), Unit::Switchboard(n));
            assert_eq!(picture(fan(0, false), &station, 10.), fan(0, false));
        }
        station.power = Power::On(0.1);
        assert_eq!(picture(board, &station, 0.), Unit::Switchboard(4));
        assert_eq!(picture(fan(0, false), &station, 0.), fan(0, false));
        station.power = Power::On(1.);
        assert_eq!(picture(fan(0, false), &station, 0.), fan(7, false));
        station.pumps[0] = true;
        assert_eq!(
            picture(Unit::Filters(false), &station, 0.),
            Unit::Filters(true)
        );
        assert_eq!(picture(fan(0, true), &station, 1.), fan(0, true));
        station.pumps[1] = true;
        assert_eq!(picture(fan(0, true), &station, 1.), fan(2, true));
        station.power = Power::Gone(1.);
        for part in [
            board,
            fan(0, true),
            fan(0, false),
            Unit::Intake(false),
            Unit::Filters(false),
        ] {
            assert_eq!(picture(part, &station, 1.), part);
        }
        assert_eq!(Pilot::Intake.state(&station, true, 1.).0, ALARM);
        assert_eq!(Pilot::Intake.state(&station, false, 1.).1, 0.);
    }
}
