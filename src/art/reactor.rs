//! Pressure vessel, primary circuit and turbine. Everything has a back to it so the
//! hall reads at eye level as well as in the cutaway.

use std::f32::consts::TAU;

use bevy::math::Vec2;

mod service;

use super::{
    palette::*,
    raster::{Material, Model, Ramp, Texture, plain, textured},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Unit {
    Vessel(bool),
    ControlRods,
    Turbine,
    Exchanger,
    FuelBay,
    Dome,
    Plunger,
    /// What is left of one that sticks in the floor.
    HotRod,
    Gantry(bool),
    Hoist,
    Bridge,
    Carriage,
    Ram,
    Coupling,
    Folded,
    Footlight(u8),
    Dispatch,
    GatePost,
    Airlock,
    Switchboard(u8),
    Filters(bool),
    Intake(bool),
    Fan {
        frame: u8,
        intake: bool,
    },
}

impl Unit {
    pub fn all() -> impl Iterator<Item = Self> {
        [
            Self::Vessel(true),
            Self::Vessel(false),
            Self::ControlRods,
            Self::Turbine,
            Self::Exchanger,
            Self::FuelBay,
            Self::Dome,
            Self::Plunger,
            Self::HotRod,
            Self::Gantry(false),
            Self::Gantry(true),
            Self::Hoist,
            Self::Bridge,
            Self::Carriage,
            Self::Ram,
            Self::Coupling,
            Self::Folded,
            Self::Footlight(0),
            Self::Footlight(1),
            Self::Footlight(2),
            Self::Dispatch,
            Self::GatePost,
            Self::Airlock,
            Self::Filters(false),
            Self::Filters(true),
            Self::Intake(false),
            Self::Intake(true),
        ]
        .into_iter()
        .chain((0..=4).map(Self::Switchboard))
        .chain((0..8).flat_map(|frame| [true, false].map(|intake| Self::Fan { frame, intake })))
    }

    pub fn model(self) -> Model {
        match self {
            Self::Vessel(full) => vessel(full),
            Self::ControlRods => control_rods(),
            Self::Turbine => turbine(),
            Self::Exchanger => exchanger(),
            Self::FuelBay => fuel_bay(),
            Self::Dome => dome(),
            Self::Plunger => plunger(),
            Self::HotRod => hot_rod(),
            Self::Gantry(west) => gantry(west),
            Self::Hoist => hoist(),
            Self::Bridge => bridge(),
            Self::Carriage => carriage(),
            Self::Ram => ram(),
            Self::Coupling => coupling(),
            Self::Folded => super::custodian::folded(),
            Self::Footlight(mode) => footlight(mode),
            Self::Dispatch => service::dispatch(),
            Self::Airlock => service::airlock(),
            Self::GatePost => service::gate_post(),
            Self::Switchboard(charge) => service::board(charge),
            Self::Filters(on) => service::filter_bank(on),
            Self::Intake(on) => service::intake(on),
            Self::Fan { frame, intake } => service::fan(frame, intake),
        }
    }
}

const ARMOUR: Material = textured(HULL, Texture::Plates(12., 9.)).rusty(0.35);
const METAL: Material = plain(IRON).rusty(0.35).grimy(0.6);
const CHALK: Material = textured(PALE, Texture::Flaking(IRON)).grimy(0.55);
const STRIPE: Material = textured(OCHRE, Texture::Flaking(IRON)).rusty(0.3);
const PIPE: Material = textured(RED, Texture::Wound(12.)).rusty(0.22);
const BLUE: Ramp = [0x062365, 0x0053b0, 0x008cea, 0x25d9ff, 0xcffaff];
const HAZARD: Material = textured(FLARE, Texture::Glowing);

/// A control rod and the striped hydraulic sleeve that drives it.
fn plunger() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [8., 8.])
        .cylinder([0., 0., 0.], 2, 4., 42., HAZARD)
        .cylinder([0., 0., 7.], 2, 6., 6., METAL)
        .cylinder([0., 0., 29.], 2, 8., 38., ARMOUR);
    for z in [29., 39., 61.] {
        m = m.cylinder([0., 0., z], 2, 9., 5., STRIPE);
    }
    m.cylinder([0., 0., 67.], 2, 5., 8., HAZARD)
        .cylinder([0., 0., 75.], 2, 6., 4., METAL)
        .outlined()
}

/// It stands askew in the plate that it has gone through.
fn hot_rod() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [9., 8.])
        .capsule([0., 0., 0.], [5., -2., 27.], 3.6, HAZARD)
        .capsule([4.2, -1.7, 22.], [4.8, -1.9, 25.], 4.6, METAL)
        .capsule([5.1, -2., 28.], [6.2, -2.5, 34.], 2.2, STRIPE);
    for turn in 0..5 {
        let way = Vec2::from_angle(TAU * turn as f32 / 5. + 0.3);
        let [x, y] = (way * 9.).to_array();
        m = m.capsule([x * 0.5, y * 0.5, 0.], [x, y, 5.], 1.8, METAL);
    }
    m.outlined()
}

/// The broad lip masks the bottom of the fuel channels. Alternating high and low
/// coolant loops leave the loading throat facing the extraction cradle clear.
fn vessel(full: bool) -> Model {
    let water = if full {
        textured(BLUE, Texture::Glowing)
    } else {
        plain(GLASS)
    };
    let fuel = if full {
        textured(COLD_LIGHT, Texture::Glowing)
    } else {
        plain(RUBBER)
    };
    let signal = if full { water } else { HAZARD };
    let mut m = Model::new()
        .shadow([0., 0.], [65., 65.])
        .cylinder(
            [0., 0., 0.],
            2,
            55.,
            7.,
            textured(PANEL, Texture::Plates(12., 8.)),
        )
        .cylinder([0., 0., 7.], 2, 51., 4., METAL)
        .turned(
            [0., 0., 10.],
            &[
                [48., 48., 0.],
                [48., 48., 7.],
                [39., 39., 17.],
                [39., 39., 23.],
            ],
            ARMOUR,
        )
        .cylinder([0., 0., 18.], 2, 47., 3., STRIPE)
        .cylinder([0., 0., 28.], 2, 42., 4., METAL)
        .cylinder([0., 0., 32.], 2, 39., 3., signal)
        .cylinder([0., 0., 35.], 2, 38., 5., CHALK)
        .cylinder([0., 0., 40.], 2, 26., 49., water)
        .cylinder([0., 0., 86.], 2, 38., 5., CHALK)
        .cylinder([0., 0., 91.], 2, 40., 3., signal)
        .cylinder([0., 0., 94.], 2, 45., 5., METAL)
        .cylinder([0., 0., 99.], 2, 41., 8., ARMOUR)
        .cylinder([0., 0., 107.], 2, 42., 2., STRIPE)
        .cylinder([0., 0., 109.], 2, 38., 3., CHALK)
        .turned(
            [0., 0., 112.],
            &[[33., 33., 0.], [30., 30., 5.], [23., 23., 9.]],
            ARMOUR,
        )
        .cylinder([0., 0., 121.], 2, 23., 3., METAL)
        .cylinder([0., 0., 124.], 2, 21., 1., water);

    for n in 0..24 {
        let a = TAU * n as f32 / 24.;
        let (y, x) = a.sin_cos();
        let at = |r: f32, z| [x * r, y * r, z];
        m = m
            .cylinder(at(48., 10.), 2, 1.6, 4., METAL)
            .cylinder(at(36., 112.), 2, 1.5, 2., METAL)
            .cylinder(
                at(27., 40.),
                2,
                1.7,
                46.,
                if n % 2 == 0 { fuel } else { plain(TEAL) },
            );
        if n % 2 == 1 {
            m = m
                .cylinder(at(33., 39.), 2, 2.4, 49., METAL)
                .cylinder(at(33., 43.), 2, 2.9, 6., STRIPE)
                .cylinder(at(33., 78.), 2, 2.9, 6., STRIPE);
            continue;
        }
        m = m
            .capsule(at(47., 14.), at(40., 31.), 3.8, CHALK)
            .capsule(at(46., 17.), at(44., 23.), 4.1, METAL)
            .cylinder(at(38., 99.), 2, 2.5, 10., METAL)
            .cylinder(at(38., 108.), 2, 2., 4., STRIPE);
        if n == 2 || n == 4 {
            continue;
        }
        let upper = n % 6 == 0;
        let z = if upper { 102. } else { 51. };
        let r = if upper { 52. } else { 48. };
        let jacket = if upper {
            PIPE
        } else {
            textured(LAGGING, Texture::Wound(6.))
        };
        m = m
            .cylinder(at(r, 1.), 2, 5., z - 2., jacket)
            .capsule(at(r, z), at(29., z), 5., jacket)
            .cylinder(at(r, 6.), 2, 6., 8., METAL)
            .cylinder(at(r, z - 12.), 2, 6., 4., METAL)
            .cylinder(at(r, z - 7.), 2, 5.6, 2., STRIPE);
        if upper {
            m = m.cylinder(at(r, 64.), 2, 5.6, 6., METAL).capsule(
                at(r, 65.),
                at(37., 53.),
                2.,
                METAL,
            );
        }
    }
    // A circular inspection catwalk. Handrail posts break the rim silhouette.
    for n in 0..16 {
        let p = |i: i32| {
            let a = TAU * i as f32 / 16.;
            [44. * a.cos(), 44. * a.sin(), 110.]
        };
        let [x, y, _] = p(n);
        m = m
            .cylinder([x, y, 98.], 2, 0.9, 12., STRIPE)
            .capsule(p(n), p(n + 1), 0.9, STRIPE);
        if n % 4 == 2 {
            m = m.cylinder([x, y, 110.], 2, 1.8, 4., HAZARD);
        }
    }
    m.outlined()
}

/// A separate assembly. It sinks into the cap when the core is pulled.
fn control_rods() -> Model {
    let mut m = Model::new();
    for x in -2..=2 {
        for y in -2..=2 {
            let d = x * x + y * y;
            if d > 5 {
                continue;
            }
            let [x, y] = [x, y].map(|n| n as f32 * 7.);
            let height = 28. - d as f32 * 2.;
            m = m
                .cylinder([x, y, 0.], 2, 2.1, height, METAL)
                .cylinder([x, y, 5.], 2, 2.7, 3., plain(BRASS))
                .cylinder([x, y, height - 8.], 2, 2.7, 8., CHALK)
                .cylinder([x, y, height], 2, 2.7, 2., PIPE);
        }
    }
    m.outlined()
}

fn turbine() -> Model {
    let paint = textured(TEAL, Texture::Flaking(IRON)).grimy(0.45);
    let mut m = Model::new()
        .shadow([0., 0.], [50., 24.])
        .cuboid([-44., -17., 0.], [44., 17., 6.], ARMOUR)
        .cuboid([-41., -14., 6.], [41., 14., 21.], METAL)
        .cylinder([-45., 0., 22.], 0, 5., 90., plain(BRASS))
        .cylinder([-37., 0., 22.], 0, 15., 45., paint)
        .cylinder([12., 0., 22.], 0, 12., 24., CHALK)
        .cuboid([-38., -17., 20.], [8., 17., 23.], METAL)
        .cylinder([38., 0., 22.], 0, 14., 3., STRIPE)
        .cylinder([41., 0., 22.], 0, 10., 1., METAL);
    for x in [-35., -23., -11., 3., 14., 31.] {
        let r = if x < 10. { 16. } else { 13. };
        m = m.cylinder([x, 0., 22.], 0, r, 2.5, METAL).cylinder(
            [x + 2.5, 0., 22.],
            0,
            r,
            1.,
            STRIPE,
        );
    }
    for x in [-28., -16.] {
        m = m
            .cylinder([x, 0., 35.], 2, 4.7, 21., PIPE)
            .capsule([x, 0., 56.], [x, -12., 56.], 4.7, PIPE)
            .cylinder([x, -12., 6.], 2, 4.7, 50., PIPE)
            .cylinder([x, 0., 48.], 2, 5.5, 4., METAL);
    }
    m.outlined()
}

fn exchanger() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [25., 24.])
        .cylinder([0., 0., 0.], 2, 21., 5., ARMOUR)
        .cylinder(
            [0., 0., 5.],
            2,
            14.,
            73.,
            textured(PANEL, Texture::Wound(7.)),
        )
        .ellipsoid([0., 0., 78.], [14., 14., 10.], CHALK)
        .cylinder([0., 0., 85.], 2, 6., 6., METAL)
        .cylinder([0., 0., 91.], 2, 3., 4., HAZARD);
    for z in [8., 24., 64., 77.] {
        m = m.cylinder([0., 0., z], 2, 15., 3., METAL).cylinder(
            [0., 0., z + 3.],
            2,
            14.4,
            3.,
            PIPE,
        );
    }
    for side in [-1., 1.] {
        let x = 18. * side;
        m = m
            .cylinder([x, 0., 0.], 2, 3., 58., PIPE)
            .capsule([x, 0., 58.], [0., 0., 58.], 3., PIPE)
            .cylinder([x, 0., 31.], 2, 4., 5., METAL)
            .cylinder([side * 3., 14., 5.], 2, 0.8, 68., STRIPE);
    }
    for i in 1..13 {
        let z = i as f32 * 5.5;
        m = m.cylinder([-3., 14., z], 0, 0.65, 6., STRIPE);
    }
    m.outlined()
}

fn fuel_bay() -> Model {
    let mut m = Model::new()
        .cuboid([-32., -16., 0.], [32., 16., 6.], ARMOUR)
        .cuboid(
            [-30., -14., 6.],
            [30., 14., 7.],
            textured(BLUE, Texture::Glowing),
        );
    for n in -4..=4 {
        for row in [-7., 0., 7.] {
            let x = n as f32 * 6.;
            m = m.cylinder([x, row, 7.], 2, 2.4, 3., plain(TEAL)).cylinder(
                [x, row, 10.],
                2,
                1.6,
                0.6,
                METAL,
            );
        }
    }
    for side in [-1., 1.] {
        let y = side * 15.;
        m = m
            .cuboid([-32., y - 1., 6.], [32., y + 1., 9.], CHALK)
            .cylinder([-32., y, 16.], 0, 1., 64., STRIPE);
        for x in [-30., -10., 10., 30.] {
            m = m.cylinder([x, y, 8.], 2, 0.9, 8., STRIPE);
        }
    }
    m.outlined()
}

fn dome() -> Model {
    let ribs = plain(PANEL).snowed(0.55);
    let mut m = Model::new()
        .cylinder([0., 0., 0.], 2, 82., 9., ARMOUR)
        .cylinder(
            [0., 0., 9.],
            2,
            76.,
            53.,
            textured(PANEL, Texture::Panels(23., 23.)).rusty(0.4),
        )
        .cylinder([0., 0., 47.], 2, 77., 11., PIPE)
        .cylinder([0., 0., 61.], 2, 79., 6., METAL)
        .ellipsoid(
            [0., 0., 62.],
            [76., 76., 43.],
            textured(PANEL, Texture::Plates(17., 22.)).snowed(0.95),
        )
        .cylinder([0., 0., 104.], 2, 16., 6., METAL)
        .cylinder([0., 0., 110.], 2, 3., 15., CHALK)
        .cylinder([0., 0., 125.], 2, 4., 5., HAZARD);
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let (y, x) = a.sin_cos();
        m = m
            .cylinder([x * 76., y * 76., 6.], 2, 2., 56., ribs)
            .capsule([x * 76., y * 76., 67.], [x * 58., y * 58., 91.], 1.6, ribs)
            .capsule([x * 58., y * 58., 91.], [x * 8., y * 8., 106.], 1.6, ribs);
    }
    m
}

/// A recessed safety strip along the edge of a channel. Side rails protect it
/// from the crane's feet. Its top is only a fraction above the floor.
fn footlight(mode: u8) -> Model {
    let light = match mode {
        0 => plain(GLASS),
        1 => textured(COLD_LIGHT, Texture::Glowing),
        _ => HAZARD,
    };
    let mut m = Model::new()
        .cuboid([-9., -3., 0.], [9., 3., 1.], ARMOUR)
        .cuboid([-7., -1.6, 1.], [7., 1.6, 1.5], light);
    for x in [-5., 0., 5.] {
        m = m.cuboid([x - 0.5, -2.5, 1.], [x + 0.5, 2.5, 2.], METAL);
    }
    m
}

/// A walkable-looking maintenance gallery high above the two flanks of
/// the vessel. The girders hang from the real roof in the first-person view.
/// The main truss bridges the bay without placing columns on the escape path.
fn gantry(west: bool) -> Model {
    let length = if west { 160. } else { 192. };
    let starts = -length * 0.5;
    let ends = -starts;
    let side = if west { 1. } else { -1. };
    let p = |along, across, z| {
        if west {
            [across, along, z]
        } else {
            [along, across, z]
        }
    };
    let frame = textured(OCHRE, Texture::Plates(12., 9.)).rusty(0.45);
    let lamp = textured(LAMPLIGHT, Texture::Glowing);
    let mut m = Model::new()
        .cuboid(p(starts, -10., 96.), p(ends, 10., 99.), ARMOUR)
        .cuboid(p(starts, -3., 76.), p(ends, 3., 80.), METAL)
        .cuboid(p(starts, -2., 80.), p(ends, 2., 85.), STRIPE);
    let bays = if west { 10 } else { 12 };
    for edge in [-9., 9.] {
        m = m
            .cuboid(p(starts, edge - 1.6, 78.), p(ends, edge + 1.6, 82.), frame)
            .cuboid(p(starts, edge - 2., 95.), p(ends, edge + 2., 100.), frame)
            .capsule(p(starts, edge, 110.), p(ends, edge, 110.), 1.05, STRIPE)
            .capsule(p(starts, edge, 105.), p(ends, edge, 105.), 0.72, METAL);
        for n in 0..=bays {
            let at = starts + n as f32 * 16.;
            m = m.cylinder(p(at, edge, 78.), 2, 1.3, 32., METAL);
            if n == 0 || n == bays || n == bays / 2 {
                m = m
                    .cylinder(p(at, edge, 100.), 2, 2.15, 71., METAL)
                    .cylinder(p(at, edge, 112.), 2, 2.7, 8., STRIPE)
                    .cylinder(p(at, edge, 130.), 2, 2.6, 4., CHALK);
            }
            if n == bays {
                continue;
            }
            m = m.capsule(p(at, edge, 82.), p(at + 16., edge, 95.), 1.45, frame);
            if n % 3 == 1 {
                m = m
                    .cuboid(
                        p(at + 2., edge - 2., 74.),
                        p(at + 14., edge + 2., 78.),
                        METAL,
                    )
                    .cuboid(
                        p(at + 2., edge - 2., 73.),
                        p(at + 14., edge + 2., 75.),
                        lamp,
                    );
            }
        }
    }
    for i in 0..bays * 3 {
        let q = starts + i as f32 * 16. / 3.;
        m = m.cuboid(p(q, -8., 99.), p(q + 1., 8., 100.), METAL);
    }
    // A windowed maintenance box, floodlights and the pipework down its side.
    let z = if west { 99. } else { 102. };
    let q = if west { 23. } else { -49. };
    m = m
        .cuboid(p(q, -12., z - 5.), p(q + 32., 11., z + 23.), ARMOUR)
        .cuboid(p(q + 2., -13., z + 6.), p(q + 30., 12., z + 18.), lamp)
        .cuboid(p(q - 3., -15., z + 23.), p(q + 35., 14., z + 26.), METAL)
        .capsule(
            p(starts, -side * 6., 87.),
            p(ends, -side * 6., 87.),
            3.8,
            PIPE,
        );
    for i in 0..4 {
        let u = q + 3. + 8. * i as f32;
        m = m.cuboid(p(u, -14., z + 4.), p(u + 2., 13., z + 20.), ARMOUR);
    }
    for at in [starts, ends] {
        m = m.cylinder(p(at, 0., 99.), 2, 2.6, 7., HAZARD);
    }
    m
}

/// The travelling block carries an empty two-pronged fuel grapple.
fn hoist() -> Model {
    let mut m = Model::new()
        .cuboid([-13., -11., -2.], [13., 11., 9.], ARMOUR)
        .cuboid([-10., -12., -7.], [10., 12., 0.], STRIPE)
        .cuboid([-6., -6., -34.], [6., 6., -25.], ARMOUR)
        .cuboid([-6.5, -6.5, -31.], [6.5, 6.5, -29.], HAZARD);
    for s in [-1., 1.] {
        m = m
            .cylinder([s * 4., 1., -26.], 2, 0.82, 21., METAL)
            .capsule([s * 4., 0., -33.], [s * 10., 0., -40.], 2.65, STRIPE)
            .capsule([s * 10., 0., -40.], [s * 8., 0., -49.], 2.4, CHALK)
            .cuboid([s * 6. - 1., 10., 0.], [s * 6. + 1., 12., 6.], HAZARD);
    }
    m
}

/// The beam spans the last few tiles of the loading aisle. The trolley
/// stops over a striped landing to exchange fuel with the walking crane.
fn bridge() -> Model {
    let mut m = Model::new()
        .cuboid([-57., -6., 0.], [57., 6., 3.], METAL)
        .cuboid([-57., -2., 3.], [57., 2., 12.], STRIPE)
        .cuboid([-57., -6., 12.], [57., 6., 15.], ARMOUR);
    for i in -5..=5 {
        let x = i as f32 * 10.;
        m = m.cuboid([x - 1., -5., 3.], [x + 1., 5., 12.], METAL);
        // Amber distance marks read on the near flange even in emergency lighting.
        if i % 2 == 0 {
            m = m.cuboid(
                [x - 3., 6., 12.],
                [x + 3., 7., 15.],
                textured(LAMPLIGHT, Texture::Glowing),
            );
        }
    }
    for x in [-52., 52.] {
        m = m
            .cuboid([x - 4., -6., 15.], [x + 4., 6., 24.], METAL)
            .cuboid([x - 3., -7., -4.], [x + 3., 7., 13.], PIPE)
            .cuboid([x - 2., 5., 5.], [x + 2., 8., 10.], HAZARD);
    }
    m
}

/// Fixed end of the telescopic ram. The wheels straddle the lower flange.
fn carriage() -> Model {
    let mut m = Model::new()
        .cylinder([0., 0., 0.], 2, 8., 32., PIPE)
        .cylinder([0., 0., 0.], 2, 9.5, 6., METAL)
        .cylinder([0., 0., 21.], 2, 10., 11., STRIPE)
        .cuboid([-17., -10., 29.], [17., 10., 37.], ARMOUR)
        .cuboid([-11., 9., 29.], [11., 12., 36.], METAL)
        .cuboid(
            [-9., 12., 30.],
            [9., 13., 34.],
            textured(LAMPLIGHT, Texture::Glowing),
        );
    for y in [-9., 9.] {
        m = m.cuboid([-15., y - 2., 36.], [15., y + 2., 44.], STRIPE);
        for x in [-11., 11.] {
            m = m.cylinder([x, y - 3., 42.], 1, 5., 6., METAL).cylinder(
                [x, y - 4., 42.],
                1,
                2.4,
                8.,
                CHALK,
            );
        }
    }
    m
}

fn ram() -> Model {
    Model::new()
        .cylinder([0., 0., 0.], 2, 5.8, 37., ARMOUR)
        .cylinder([0., 0., 0.], 2, 6.5, 4., STRIPE)
        .cylinder([0., 0., 5.], 2, 6.1, 2., METAL)
}

fn coupling() -> Model {
    Model::new()
        .cylinder([0., 0., 0.], 2, 4., 37., plain(PALE))
        .cylinder([0., 0., 0.], 2, 8., 7., METAL)
        .cylinder([0., 0., 1.], 2, 8.5, 2., HAZARD)
}
