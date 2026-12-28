//! The lamps, freight and forgotten tools on the edges of the squares.
//! A narrow sign uses the old lamp socket. Cargo is hard cover.

use super::*;

const CAP: Material = textured(SNOW, Texture::Snow);
const BLUE: Material = textured(COLD_LIGHT, Texture::Glowing);
const RED_LENS: Material = textured(FLARE, Texture::Glowing);
const GREEN_LENS: Material = textured(JADE, Texture::Glowing);
const DARK: Material = plain(COAL);
const HIDE: Material = textured(LEATHER, Texture::Creased).grimy(0.52);

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for land in Land::ALL {
        let (lamp, cargo) = match land {
            Land::Works => (signal(), coil()),
            Land::Woods => (table(), barrow()),
            Land::Waste => (windsock(0), mail()),
            Land::City => (arrow(), news()),
            Land::Ice => (tripod(), sledge()),
            Land::Institute => (cuttings(), monitor()),
        };
        models.push((Look::Street(Street::Local(land)), lamp));
        models.push((Look::Trade(land), cargo));
    }
    for i in 0..7 {
        models.push((Look::Sleeve(i), windsock(i)));
    }
}

pub(super) fn fitting(land: Land) -> (Vec3, f32, f32) {
    match land {
        Land::Works => (Vec3::new(1., 0.21, 0.08), 48., 68.),
        Land::Woods => (Vec3::new(1., 0.68, 0.27), 41., 78.),
        Land::Waste => (Vec3::new(1., 0.49, 0.16), 61., 87.),
        Land::City => (Vec3::new(0.22, 0.84, 1.), 48., 89.),
        Land::Ice => (Vec3::new(0.29, 0.84, 1.), 38., 72.),
        Land::Institute => (Vec3::new(0.07, 0.99, 0.49), 23., 67.),
    }
}

fn base() -> Model {
    Model::new()
        .shadow([0., 0.], [7., 7.])
        .cuboid([-5., -5., 0.], [5., 5., 6.], SANDSTONE)
}

/// A signal at danger and one cast number plate. The target facing across
/// the line has lost its lower pane.
fn signal() -> Model {
    let mut m = base()
        .cuboid([-2., -2., 6.], [2., 2., 48.], IRONWORK)
        .cuboid([-3., -3., 20.], [3., 3., 27.], FRAME)
        .cuboid([-6., -5., 32.], [6., 4., 58.], EDGE)
        .cuboid([-5., 4., 33.], [5., 5., 57.], DARK)
        .cuboid([-7., -6., 58.], [7., 8., 60.], CAP);
    for (z, material) in [(37.6, SLATE), (45., HOT), (52.5, RED_LENS)] {
        m = m.cylinder([0., 5., z], 1, 3.2, 1.65, material).cuboid(
            [-5., 4., z + 3.],
            [5., 9., z + 4.],
            IRONWORK,
        );
    }
    m
}

/// A cedar feeding table with a few bright berries left on the tray.
fn table() -> Model {
    let mut m = base()
        .cuboid([-2., -2., 3.], [2., 2., 37.], OAK)
        .cuboid([-10., -7., 29.], [10., 7., 31.], OAK)
        .cuboid([-3., -3., 37.], [3., 3., 43.], LIGHT);
    for side in [-1., 1.] {
        let x = 7. * side;
        m = m
            .cuboid([x - 1., -1., 31.], [x + 1., 1., 42.], OAK)
            .capsule([0., 0., 20.], [x, 0., 30.], 1.2, OAK);
    }
    for i in 0..8 {
        let x = i as f32 * 2.7 - 10.8;
        let h = 47. - (x + 1.35).abs() * 0.6;
        m = m.cuboid([x, -9., h], [x + 2.7, 9., h + 2.3], PAINT).cuboid(
            [x, -8., h + 2.3],
            [x + 2.7, 8., h + 4.1],
            CAP,
        );
    }
    for (x, y) in [(-5., 2.), (3., 4.), (1., 3.), (-3., 3.), (6., 2.)] {
        m = m.ellipsoid([x, y, 32.], [1.4; 3], plain(RED));
    }
    m
}

/// The same 4.5 second gust cycle that pushes a player across the runway
/// also turns the sleeve. The seventh pose hangs slack when the wind dies.
fn windsock(frame: u8) -> Model {
    let mut m = base()
        .cylinder([0., 0., 4.], 2, 1.5, 58., IRONWORK)
        .cylinder([0., 0., 60.], 2, 2.35, 3.8, HOT);
    for i in 0..4 {
        m = m.cylinder([0., 0., 6. + i as f32 * 10.], 2, 1.67, 4.8, PAINT);
    }
    let sign = if frame < 3 { 1. } else { -1. };
    let slack = frame == 6;
    let end = if slack {
        [5., 0., 54.]
    } else {
        [0., sign * 5., 53.]
    };
    m = m.capsule([0., 0., 57.], end, 0.75, EDGE);
    let wave = [-1.6, 1.9, 0.25][frame as usize % 3];
    for i in 0..6 {
        let x = i as f32;
        let r = 4.9 - x * 0.54;
        let paint = if i % 2 == 0 { PAINT } else { plain(RIME) };
        let z = 52. - x * (1.24 + wave * 0.14);
        if slack {
            m = m.cylinder([6., 0., 51. - x * 4.1], 2, r, 4.35, paint);
        } else {
            let at = 5. + x * 4.5;
            let flutter = x * 0.36 * wave;
            m = m.cylinder(
                [flutter, sign * at - if sign < 0. { 4.8 } else { 0. }, z],
                1,
                r,
                4.8,
                paint,
            );
        }
    }
    m
}

/// The subway entrance is still indicated by an ice-blue neon arrow.
fn arrow() -> Model {
    let mut m = base()
        .cuboid([-1.8, -1.8, 6.], [1.8, 1.8, 55.], SLATE)
        .cuboid([-14., -4., 37.], [14., 4., 57.], EDGE)
        .cuboid([-15., -5., 57.], [15., 5., 59.], CAP);
    for y in [4.1, -4.1] {
        m = m.capsule([-10., y, 47.], [9., y, 47.], 1.32, BLUE);
        for sign in [-1., 1.] {
            m = m.capsule([-10., y, 47.], [-3., y, 47. + sign * 6.], 1.43, BLUE);
        }
    }
    m
}

fn tripod() -> Model {
    let mut m = Model::new().shadow([0., 0.], [8., 8.]);
    for i in 0..3 {
        let [x, y] = circle(i, 3);
        m = m
            .capsule([x * 7., y * 7., 0.], [x * 2., y * 2., 33.], 1.3, FRAME)
            .ellipsoid([x * 7., y * 7., 1.], [2., 2., 2.3], EDGE);
    }
    m.cuboid([-4., -4., 30.], [4., 4., 33.], EDGE)
        .cylinder([-8., 0., 37.], 0, 4.8, 16., PAINT)
        .cylinder([7., 0., 37.], 0, 3.9, 2., BLUE)
        .cylinder([-10., 0., 37.], 0, 2.6, 3., SLATE)
        .cuboid([-3., -3., 41.], [3., 3., 44.], CAP)
}

/// Green cultures between two porcelain rails.
fn cuttings() -> Model {
    let mut m = base()
        .cuboid([-6., -5., 6.], [6., 5., 13.], SLATE)
        .cuboid([-5., -4., 13.], [5., 4., 31.], plain(GLASS))
        .cuboid([-6., -6., 31.], [6., 6., 35.], SANDSTONE);
    for i in 0..6 {
        let z = 14. + i as f32 * 2.9;
        let side = if i % 2 == 1 { -1. } else { 1. };
        m = m
            .capsule([0., 4., z], [side * 3., 4., z + 1.6], 1., GREEN_LENS)
            .capsule([4., 0., z], [4., side * 3., z + 1.6], 1., GREEN_LENS);
    }
    for x in [-5., 4.] {
        m = m.cuboid([x, 4., 9.], [x + 1.5, 5., 34.], BONE);
    }
    m
}

/// A cable drum lying in its chocks, stained copper on the unwound side.
fn coil() -> Model {
    let mut m =
        Model::new()
            .shadow([0., 0.], [10., 9.])
            .cylinder([-7., 0., 12.], 0, 7.8, 14., SLATE);
    for side in [-7.8, 6.] {
        m = m.cylinder([side, 0., 12.], 0, 10.1, 1.8, EDGE).cuboid(
            [side, -8., 0.],
            [side + 1.8, 8., 6.],
            OAK,
        );
    }
    for i in 0..6 {
        let start = -6. + i as f32 * 2.;
        m = m.cylinder([start, 0., 12.], 0, 8.55, 1.52, COPPER);
    }
    m.cylinder([7.8, 0., 12.], 0, 4.1, 1., FRAME)
        .cylinder([8.8, 0., 12.], 0, 2.4, 0.6, DARK)
        .capsule([-7., -4., 21.], [7., 1., 21.], 1.7, CAP)
}

/// A handcart of last year's resin, one bottle missing.
fn barrow() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [9., 11.])
        .cuboid([-6., -7., 5.], [6., 7., 14.], OAK)
        .cuboid([-7., -8., 12.], [7., 8., 14.], EDGE);
    for x in [-7., 6.] {
        m = m.cylinder([x, -1., 5.], 0, 5., 1.4, IRONWORK).capsule(
            [x, 3., 8.],
            [x, 13., 18.],
            1.1,
            OAK,
        );
    }
    for (x, y) in [(-3., -3.), (-3., 3.), (3., -3.)] {
        m = m
            .cylinder([x, y, 14.], 2, 2.65, 6., plain(TEAL))
            .cylinder([x, y, 20.], 2, 1.6, 2., plain(GLASS))
            .cylinder([x, y, 22.], 2, 1.8, 1., COPPER);
    }
    m.ellipsoid([3., 3., 15.], [3.7, 3.8, 2.1], CAP)
}

/// Sealed canvas bags, a ticket and one small red valise.
fn mail() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [10., 10.])
        .cuboid([-8., -7., 0.], [8., 7., 3.], OAK)
        .cuboid([-8., -5., 3.], [4., 6., 11.], PAINT)
        .cuboid([0., -5.3, 3.], [2., 6.3, 11.], COPPER);
    for (x, y, z) in [(4., -3., 13.), (-3., 2., 17.)] {
        let mat = textured(PAPER, Texture::Creased).grimy(0.7);
        m = m
            .ellipsoid([x, y, z], [5., 5.5, 9.], mat)
            .cylinder([x, y, z + 7.], 2, 2.5, 2., OAK)
            .ellipsoid([x, y, z + 10.], [3., 3.5, 1.8], mat)
            .cuboid(
                [x + 2.6, y - 2., z],
                [x + 4.9, y + 0.3, z + 5.],
                plain(PALE),
            );
    }
    m
}

/// A rack of papers below the last tram map.
fn news() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [8., 9.])
        .cuboid([-7., -7., 0.], [7., 7., 12.], SLATE)
        .cuboid([-6., -7., 12.], [-3., 7., 33.], PAINT)
        .cuboid([-3., -6., 16.], [-2., 6., 32.], plain(PAPER))
        .cuboid([-7., -8., 33.], [1., 8., 35.], CAP);
    for layer in 0..4 {
        let z = 12. + layer as f32 * 2.;
        m = m.cuboid([-2., -6., z], [7., 6., z + 1.7], plain(PAPER));
    }
    m.cuboid([1., -7., 10.], [3., 7., 20.], HIDE)
        .capsule([-1.9, -4., 20.], [-1.9, 4., 27.], 0.91, PAINT)
        .capsule([-1.9, 2., 18.], [-1.9, 1., 30.], 0.82, plain(TEAL))
}

fn sledge() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [9., 11.])
        .cuboid([-7., -9., 4.], [7., 8., 7.], OAK)
        .cuboid([-6., -8., 7.], [6., 7., 17.], HIDE)
        .capsule([-5., -3., 19.], [5., -3., 19.], 3.9, PAINT)
        .capsule([-5., 4., 18.], [5., 4., 18.], 3., CAP);
    for x in [-5., 5.] {
        m = m
            .cuboid([x - 1., -10., 0.], [x + 1., 10., 4.], SLATE)
            .capsule([x, 10., 2.], [x, 14., 8.], 1.1, EDGE)
            .cuboid([x - 1., -8.5, 6.], [x + 1., 7.5, 22.], OAK);
    }
    m
}

fn monitor() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [9., 9.])
        .cuboid([-7., -6., 3.], [7., 6., 14.], SLATE)
        .cuboid([-8., -7., 14.], [8., 7., 27.], BONE)
        .cuboid([-7., 6., 16.], [5., 8., 25.], DARK)
        .cuboid([5.4, 7., 20.], [7., 8., 23.], HOT)
        .cuboid([-7., -5., 27.], [5., 5., 29.], CAP);
    let mut last = [-6., 8.1, 20.];
    for (x, z) in [(-3., 20.), (-1., 23.), (1., 18.), (2., 20.), (4., 20.)] {
        m = m.capsule(last, [x, 8.1, z], 0.54, GREEN_LENS);
        last = [x, 8.1, z];
    }
    for (x, y) in [(-5., -5.), (5., -5.), (-5., 5.), (5., 5.)] {
        m = m.cylinder([x - 1., y, 2.], 0, 2., 2., EDGE);
    }
    m
}
