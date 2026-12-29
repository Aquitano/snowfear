//! The eight branch yards. Foundations sit on existing walls and supports.
//! Above the fighting floor there is room for a moving part with its own lamp.

use super::*;

const STEEL: Material = textured(HULL, Texture::Plates(14., 11.)).rusty(0.25);
const BLACK: Material = plain(SOOT);
const TRIM: Material = textured(PALE, Texture::Flaking(IRON))
    .grimy(0.38)
    .snowed(0.7);
const HONEY: Material = textured(LEMON, Texture::Glowing);
const COLD: Material = textured(AZURE, Texture::Glowing);

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for (stop, scenery, works) in [
        (Stop::Foundry, hot_wall(), shutter()),
        (Stop::Sawmill, cantilever(), carriage()),
        (Stop::Observatory, supports(), telescope()),
        (Stop::Breakwater, icebreaker(), hook()),
        (Stop::Flooded, sluice(), gate()),
        (Stop::Skyline, passage(), lift()),
        (Stop::Crevasse, pylons(), gondola()),
        (Stop::Vault, theatre(), scanner()),
    ] {
        models.push((Look::Monument(stop), scenery));
        models.push((Look::Rigging(stop), works));
    }
}

// Cast-iron ladder with snow caught on the last few rungs.
fn ladder(mut m: Model, x: f32, y: f32, bottom: f32, steps: usize, paint: Material) -> Model {
    let high = bottom + steps as f32 * 6.;
    for dx in [-5., 5.] {
        m = m.cylinder([x + dx, y, bottom], 2, 1.25, high - bottom + 3., paint);
    }
    for i in 0..steps {
        let z = bottom + 6. * i as f32 + 3.;
        m = m.cylinder([x - 5., y, z], 0, 0.9, 10., EDGE);
    }
    m
}

// The rollers of the furnace door have jumped the left guide. A lip of
// orange remains at its foot when it slams shut between charges.
fn hot_wall() -> Model {
    let brick = textured(BRICK, Texture::Bricks).grimy(0.8);
    let mut m = Model::new()
        .cuboid([-47., -8., 0.], [47., 9., 67.], brick)
        .cuboid([-28., 9., 2.], [28., 10., 56.], BLACK)
        .cuboid([-22., 10., 4.], [22., 11., 41.], HOT)
        .cuboid([-18., 11., 5.], [18., 12., 22.], HONEY)
        .cuboid([-24., 9., 0.], [24., 16., 5.], STEEL)
        .cuboid([-49., -12., 66.], [49., 17., 71.], EDGE)
        .cuboid([-32., 9., 55.], [32., 16., 62.], FRAME)
        .cylinder([-30., 0., 84.], 0, 10., 60., STEEL);
    for side in [-1., 1.] {
        let x = 33. * side;
        m = m
            .cylinder([x, 0., 61.], 2, 11., 53., brick)
            .cylinder([x, 0., 111.], 2, 12., 6., IRONWORK)
            .cylinder([x, 0., 117.], 2, 9., 1., BLACK)
            .cuboid([x - 4., 7., 0.], [x + 4., 15., 70.], IRONWORK)
            .cuboid([x - 2., 15., 9.], [x + 2., 17., 56.], PAINT)
            .cylinder([x, 8., 49.], 1, 5., 10., FRAME)
            .cylinder([x, 18., 49.], 1, 3.5, 1., HOT)
            .capsule([x, 7., 97.], [x, 12., 72.], 4., COPPER)
            .capsule([x, 12., 72.], [x * 0.55, 16., 66.], 3.1, COPPER);
        for z in [79., 96., 107.] {
            m = m.cylinder([x, 0., z], 2, 11.6, 3., IRONWORK);
        }
        let x = side * 24.;
        m = m.cuboid([x - 2., 10., 2.], [x + 2., 19., 66.], EDGE);
    }
    for x in [-22., -10., 2., 14.] {
        m = m.capsule([x, 17., 56.], [x + 5., 17., 61.], 1.8, BLACK);
    }
    ladder(m, 43., 13., 3., 12, FRAME)
}

fn shutter() -> Model {
    let mut m = Model::new()
        .cuboid(
            [-22., -1., 0.],
            [22., 4., 36.],
            textured(IRON, Texture::Folds(4.)).rusty(0.55),
        )
        .cuboid([-23., -2., 0.], [23., 5., 4.], FRAME)
        .cuboid([-12., 4., 9.], [12., 6., 21.], BLACK);
    for x in [-17., 17.] {
        m = m
            .cuboid([x - 2., 3., 1.], [x + 2., 7., 36.], PAINT)
            .cylinder([x, 2., 36.], 2, 1.6, 27., BLACK);
    }
    for x in [-8., -4., 0., 4., 8.] {
        m = m.cuboid([x - 1., 6., 11.], [x + 1., 7., 19.], HOT);
    }
    m
}

// Built out over the clearing from the end of the shed. No roots are
// part of this crane, so the player can still fell every tree in the yard.
fn cantilever() -> Model {
    let stained = textured(DARK_WOOD, Texture::Planks(0, 7.)).snowed(0.35);
    let mut m = Model::new()
        .cuboid([-9., -9., 0.], [8., 9., 142.], stained)
        .cuboid([6., -8., 60.], [65., 8., 88.], OAK)
        .cuboid([4., -12., 87.], [67., 14., 92.], SLATE)
        .cuboid([-146., -6., 99.], [51., 6., 104.], EDGE)
        .cuboid([-146., -6., 114.], [51., 6., 119.], stained)
        .cuboid([-9., -8., 139.], [10., 8., 146.], STEEL)
        .cuboid([-3., -4., 146.], [4., 4., 151.], HOT)
        .capsule([-143., 0., 116.], [0., 0., 142.], 1.65, BLACK)
        .capsule([-76., 0., 116.], [0., 0., 142.], 1.65, BLACK)
        .capsule([0., 0., 142.], [46., 0., 116.], 2., BLACK);
    for i in 0..10 {
        let x = i as f32 * 19. - 142.;
        m = m
            .capsule([x, 0., 116.], [x + 9.5, 0., 102.], 3., OAK)
            .capsule([x + 9.5, 0., 102.], [x + 19., 0., 116.], 3., OAK);
    }
    for z in [53., 85., 97., 108., 126.] {
        m = m.cuboid([-10., -11., z], [10., 11., z + 4.], IRONWORK);
    }
    for x in [18., 32., 46.] {
        m = m
            .cuboid([x - 5., 8., 72.], [x + 5., 9., 83.], LIGHT)
            .cuboid([x, 9., 72.], [x + 1., 10., 83.], stained);
    }
    ladder(m, 1., 13., 3., 20, FRAME)
}

fn carriage() -> Model {
    let mut m = Model::new()
        .cuboid([-12., -6., 19.], [12., 6., 31.], PAINT)
        .cuboid([-15., -7., 27.], [15., 7., 32.], STEEL)
        .cuboid([-10., 7., 22.], [10., 8., 26.], LIGHT)
        .cylinder([0., -3., 0.], 1, 21., 3., plain(PALE).rusty(0.37))
        .cylinder([0., -7., 0.], 1, 6., 12., IRONWORK)
        .cylinder([0., 5., 0.], 1, 3.5, 3., COPPER);
    for side in [-1., 1.] {
        m = m
            .capsule([8. * side, 4., 19.], [0., 4., 0.], 3., PAINT)
            .cylinder([side * 9., -8., 34.], 1, 5., 16., FRAME);
    }
    for tooth in 0..22 {
        let [x, z] = circle(tooth, 22);
        m = m.capsule(
            [x * 20., -2., z * 20.],
            [x * 23. - z * 2., -2., z * 23. + x * 2.],
            1.5,
            TRIM,
        );
    }
    m
}

// The path to the instruments still goes under the bridge between the two towers.
fn supports() -> Model {
    let mut m = Model::new()
        .cuboid([-45., -12., 56.], [45., 12., 65.], STEEL)
        .cuboid([-24., -10., 65.], [24., 10., 73.], TRIM)
        .cylinder([0., 0., 71.], 2, 14., 12., COPPER)
        .cylinder([0., 0., 81.], 2, 16., 4., SLATE);
    for side in [-1., 1.] {
        let x = 32. * side;
        m = m
            .cuboid([x - 13., -8., 0.], [x + 13., 8., 59.], SLATE)
            .cuboid([x - 15., -11., 43.], [x + 15., 11., 48.], SANDSTONE)
            .cuboid([x - 9., 8., 49.], [x + 9., 9., 56.], LIGHT)
            .cuboid([x - 1., 9., 49.], [x + 1., 10., 56.], BLACK)
            .cuboid([x - 10., 12., 59.], [x + 10., 14., 62.], COLD)
            .capsule([x, 0., 66.], [x * 0.47, 0., 78.], 2.8, COPPER);
    }
    works::wheel(m, [0., 16., 84.], 17., 1, COPPER)
}

// Brass optical tube and frost shield pitched towards the horizon. Each
// collar lies in a plane normal to the tube, including the reflecting lens.
fn telescope() -> Model {
    let d = Vec3::new(0.86, -0.22, 0.52).normalize();
    let up = d.cross(Vec3::Z).normalize();
    let across = d.cross(up);
    let at = |t: f32, radius: f32, i| {
        let [a, b] = circle(i, 20);
        (d * t + (up * a + across * b) * radius).to_array()
    };
    let mut m = Model::new()
        .capsule(at(-43., 0., 0), at(-20., 0., 0), 6., COPPER)
        .capsule(at(-27., 0., 0), at(27., 0., 0), 12., SLATE)
        .capsule(at(28., 0., 0), at(55., 0., 0), 15., TRIM)
        .capsule(at(49., 0., 0), at(69., 0., 0), 14., BLACK)
        .cylinder([0., -17., 0.], 1, 6., 35., IRONWORK)
        .capsule([-7., 0., -1.], [-21., 3., -27.], 4., COPPER)
        .cylinder([-21., 3., -31.], 2, 9., 12., IRONWORK);
    for (t, r, w, mat) in [
        (-30., 10., 3., COPPER),
        (-18., 12., 2., TRIM),
        (16., 12., 2., COPPER),
        (29., 15., 3., FRAME),
        (51., 15., 3., COPPER),
        (61., 15., 3., SLATE),
        (69., 15., 4., COPPER),
        (74., 13., 2., COLD),
    ] {
        for i in 0..20 {
            m = m.capsule(at(t, r, i), at(t, r, i + 1), w, mat);
        }
    }
    for i in 0..10 {
        m = m.capsule(at(81., 11., i), at(81., 11., i + 10), 2.2, COLD);
    }
    m
}

// The Breakwater's western ship is frozen in up to the waterline.
// The prow gets narrower and the red lower hull ends short of the deck.
fn icebreaker() -> Model {
    let oxide = textured(RED, Texture::Plates(19., 9.))
        .rusty(0.61)
        .grimy(0.26);
    let mut m = Model::new()
        .cuboid([-57., -77., -3.], [95., -8., 33.], STEEL)
        .cuboid([-59., -78., 33.], [97., -7., 39.], TRIM)
        .cuboid([-54., -77., -3.], [96., -6., 12.], oxide)
        .cuboid([-48., -63., 38.], [11., -17., 62.], OAK)
        .cuboid([-51., -66., 61.], [14., -14., 75.], TRIM)
        .cuboid([-54., -68., 74.], [16., -11., 79.], EDGE)
        .cylinder([-18., -35., 79.], 2, 4., 58., IRONWORK)
        .cylinder([-18., -35., 135.], 2, 3., 6., HOT)
        .cuboid([-43., -38., 109.], [7., -32., 113.], TRIM)
        .capsule([-18., -35., 130.], [9., -14., 76.], 1., BLACK)
        .capsule([-18., -35., 130.], [-52., -14., 76.], 1., BLACK);
    for line in 0..5 {
        let n = line as f32;
        m = m
            .cuboid(
                [95. + 9. * n, -76. + 6. * n, n * 6.],
                [105. + 9. * n, -9. - 6. * n, 36.],
                STEEL,
            )
            .cuboid(
                [95. + 9. * n, -78. + 6. * n, 34.],
                [106. + 9. * n, -7. - 6. * n, 41.],
                TRIM,
            );
    }
    for i in 0..6 {
        let x = -48. + i as f32 * 10.;
        m = m.cuboid(
            [x, -14., 63.],
            [x + 8., -13., 73.],
            if i == 2 { BLACK } else { LIGHT },
        );
    }
    for i in 0..10 {
        let x = -48. + i as f32 * 15.;
        m = m.cylinder([x, -8., 26.], 1, 4., 2., COPPER).cylinder(
            [x, -6., 26.],
            1,
            3.,
            1.,
            if i % 3 == 2 { LIGHT } else { BLACK },
        );
    }
    for x in [57., 81.] {
        m = m
            .cylinder([x, -39., 39.], 2, 10., 50., oxide)
            .cylinder([x, -39., 72.], 2, 10.5, 6., TRIM)
            .cylinder([x, -39., 85.], 2, 11., 6., BLACK);
    }
    // A derrick swings the old cargo hook out above the floes.
    m = m
        .cylinder([19., -21., 38.], 2, 8., 67., FRAME)
        .cylinder([19., -21., 98.], 2, 9., 7., STEEL)
        .capsule([19., -21., 71.], [45., 43., 94.], 5., FRAME)
        .capsule([19., -21., 102.], [45., 43., 94.], 1.7, BLACK)
        .cuboid([39., 37., 91.], [51., 49., 99.], PAINT)
        .cuboid([41., 49., 93.], [49., 50., 97.], LIGHT);
    ladder(m, -7., -4., 3., 9, TRIM)
}

fn hook() -> Model {
    let mut m = Model::new().cylinder([0., 0., 0.], 2, 3., 20., EDGE);
    for x in [-4., 4.] {
        m = m.cylinder([x, 0., 11.], 2, 1., 55., BLACK);
    }
    m.cuboid([-8., -6., 7.], [8., 6., 17.], FRAME)
        .cuboid([-6., 6., 9.], [6., 7., 13.], HOT)
        .capsule([0., 0., 1.], [7., 0., -5.], 2.4, IRONWORK)
        .capsule([7., 0., -5.], [4., 0., -11.], 2.4, IRONWORK)
        .capsule([4., 0., -11.], [-4., 0., -11.], 2.4, IRONWORK)
        .capsule([-4., 0., -11.], [-8., 0., -3.], 2., EDGE)
}

// Flooded pump hall. Old tide stains cut across the service grate. Both
// intakes disappear behind the same heavy guillotine when the pumps catch.
fn sluice() -> Model {
    let teal = textured(TEAL, Texture::Folds(5.)).rusty(0.42);
    let mut m = Model::new()
        .cuboid([-48., -8., 0.], [48., 10., 78.], STEEL)
        .cuboid([-46., 10., 54.], [46., 13., 75.], teal)
        .cuboid([-50., -10., 75.], [50., 18., 82.], TRIM)
        .cuboid([-27., 12., 65.], [27., 15., 70.], BLACK);
    for side in [-1., 1.] {
        let x = side * 19.;
        m = m
            .cylinder([x, 10., 25.], 1, 18., 5., COPPER)
            .cylinder([x, 15., 25.], 1, 15., 1., BLACK)
            .cylinder([x, 16., 25.], 1, 13., 1., COLD)
            .cylinder([x, 17., 25.], 1, 5., 3., EDGE)
            .cylinder([x, 0., 80.], 2, 9., 14., teal)
            .cylinder([x, 0., 93.], 2, 10., 4., FRAME)
            .cylinder([x, 0., 97.], 2, 4., 7., HOT);
        for i in 0..8 {
            let [a, b] = circle(i, 8);
            m = m.capsule([x, 18., 25.], [x + a * 13., 18., 25. + b * 13.], 1.8, STEEL);
        }
        let x = side * 42.;
        m = m.cylinder([x, 14., 0.], 2, 5., 82., PAINT);
        for z in [8., 39., 61., 71.] {
            m = m.cylinder([x, 14., z], 2, 6., 3., EDGE);
        }
    }
    for i in 0..7 {
        let x = -24. + i as f32 * 7.;
        m = m.cuboid(
            [x, 15., 66.],
            [x + 5., 16., 69.],
            if i < 5 { COLD } else { HOT },
        );
    }
    m
}

fn gate() -> Model {
    let mut m = Model::new()
        .cuboid(
            [-37., -3., 0.],
            [37., 2., 38.],
            textured(TEAL, Texture::Folds(6.)).rusty(0.48),
        )
        .cuboid([-38., -4., 0.], [38., 5., 6.], FRAME)
        .cuboid([-38., -4., 32.], [38., 5., 38.], TRIM);
    for x in [-31., -21., -11., -1., 9., 19., 29.] {
        m = m.capsule([x, 5., 1.], [x + 5., 5., 5.], 1.8, BLACK);
    }
    for x in [-34., -10., 10., 34.] {
        m = m.cuboid([x - 2., 2., 6.], [x + 2., 4., 32.], IRONWORK);
    }
    m
}

// The lift shaft on the right feeds two glazed galleries. A reception desk,
// a plant and a single chair are visible between the blue panes.
fn passage() -> Model {
    let steel = textured(DENIM, Texture::Plates(10., 15.)).snowed(0.38);
    let neon = textured(AMBER, Texture::Glowing);
    let mut m = Model::new();
    for x in [-104., 104.] {
        m = m
            .cuboid([x - 6., -6., 0.], [x + 6., 6., 143.], steel)
            .cuboid([x - 12., -12., 56.], [x + 12., 12., 139.], SANDSTONE)
            .cuboid([x - 15., -15., 140.], [x + 15., 15., 147.], EDGE)
            .cuboid([x - 4., -4., 147.], [x + 4., 4., 173.], STEEL)
            .cuboid([x - 2., -2., 173.], [x + 2., 2., 185.], neon)
            .cuboid([x - 3., 6., 6.], [x + 3., 7., 56.], COLD)
            .cuboid([x - 11., 12., 59.], [x - 9., 13., 137.], neon);
        for z in [74., 84., 113., 123.] {
            m = m.cuboid([x - 7., 12., z], [x + 8., 13., z + 6.], LIGHT);
        }
    }
    for level in [66., 101.] {
        m = m
            .cuboid([-94., -11., level], [94., 11., level + 6.], STEEL)
            .cuboid(
                [-94., -10., level + 6.],
                [94., -9., level + 30.],
                plain(GLASS),
            )
            .cuboid([-94., -11., level + 30.], [94., 11., level + 35.], TRIM)
            .cuboid([-96., 11., level + 2.], [96., 12., level + 4.], neon);
        for i in 0..12 {
            let x = -90. + i as f32 * 15.;
            m = m
                .cuboid([x - 1., 9., level + 5.], [x + 1., 11., level + 30.], STEEL)
                .cuboid(
                    [x + 1., 8., level + 16.],
                    [x + 14., 9., level + 30.],
                    textured(GLASS, Texture::Pane(5)),
                );
            if (i + level as i32) % 4 != 0 {
                m = m.cuboid([x + 2., 0., level + 28.], [x + 13., 6., level + 30.], LIGHT);
            }
        }
        for x in [-60., 21.] {
            m = m
                .cuboid([x, -2., level + 6.], [x + 6., 4., level + 12.], PAINT)
                .ellipsoid([x + 3., 1., level + 17.], [6., 5., 7.], plain(LEAF));
        }
    }
    m = m
        .cuboid([41., -2., 72.], [73., 6., 85.], OAK)
        .cuboid([48., -1., 85.], [59., 1., 92.], COLD)
        .cuboid([-39., 2., 107.], [-27., 6., 116.], PAINT)
        .cuboid([-39., 0., 107.], [-27., 2., 123.], PAINT);
    for x in [96., 112.] {
        m = m.cylinder([x, 14., 2.], 2, 1.75, 141., BLACK);
    }
    m
}

fn lift() -> Model {
    Model::new()
        .cuboid([-13., -7., 0.], [13., 7., 28.], PAINT)
        .cuboid([-15., -8., 0.], [15., 8., 4.], EDGE)
        .cuboid([-15., -8., 25.], [15., 9., 30.], TRIM)
        .cuboid([-10., 7., 11.], [10., 8., 23.], LIGHT)
        .cuboid([-1., 8., 11.], [1., 9., 24.], BLACK)
        .cuboid([13., -5., 11.], [14., 5., 23.], LIGHT)
}

// A survey tram on the two rocks safe from the maw. The two cables are one
// tile out of square, just like their footings. The wheel follows that line.
fn pylons() -> Model {
    let mut m = Model::new();
    for side in [-1., 1.] {
        let x = 88. * side;
        let y = -8. * side;
        m = m
            .cuboid([x - 6., y - 6., 0.], [x + 6., y + 6., 126.], STEEL)
            .cuboid([x - 4., y + 6., 13.], [x + 4., y + 8., 118.], FRAME)
            .cuboid([x - 9., y - 21., 120.], [x + 9., y + 21., 128.], TRIM)
            .cuboid([x - 4., y - 4., 128.], [x + 4., y + 4., 136.], PAINT)
            .cuboid([x - 2., y - 2., 136.], [x + 2., y + 2., 142.], HOT);
        for z in [24., 41., 73., 101.] {
            m = m.cuboid([x - 7., y - 8., z], [x + 7., y + 9., z + 4.], IRONWORK);
        }
        for off in [-12., 12.] {
            m = m
                .cylinder([x, y + off - 3., 129.], 1, 6., 6., FRAME)
                .capsule([x, y, 92.], [x, y + off * 1.5, 120.], 2.3, EDGE);
        }
        for i in 0..6 {
            let [u, v] = circle(i, 6);
            m = m.capsule(
                [x + u * 7., y + v * 7., 8.],
                [x + u * 9., y + v * 10., 17. + i as f32 * 2.],
                3.8,
                CRYSTAL,
            );
        }
    }
    for y in [-12., 12.] {
        m = m.capsule([-88., 8. + y, 134.], [88., -8. + y, 134.], 1.6, BLACK);
    }
    m
}

fn gondola() -> Model {
    let mut m = Model::new()
        .cuboid([-24., -15., 0.], [24., 15., 35.], PAINT)
        .cuboid([-26., -16., 0.], [26., 16., 5.], IRONWORK)
        .cuboid([-27., -18., 34.], [27., 18., 40.], TRIM)
        .cuboid([-25., -16., 13.], [25., 16., 31.], plain(GLASS))
        .cuboid([-26., -2., 7.], [-24., 14., 11.], TRIM)
        .cuboid([24., -12., 15.], [26., 12., 29.], LIGHT)
        .cuboid([26., -1., 15.], [27., 1., 29.], STEEL)
        .cuboid([-6., 1., 36.], [6., 10., 67.], STEEL);
    for x in [-22., -7., 8.] {
        m = m.cuboid(
            [x, 16., 15.],
            [x + 12., 17., 30.],
            if x < 0. { LIGHT } else { BLACK },
        );
    }
    for x in [-19., 19.] {
        m = m.capsule([x, -2., 38.], [0., 4., 58.], 2.75, FRAME).cuboid(
            [x - 2., 0., -3.],
            [x + 2., 7., 0.],
            COLD,
        );
    }
    m.cuboid([-11., -7., 64.], [11., 7., 69.], STEEL)
        .cylinder([-7., -4., 73.], 1, 5., 8., COPPER)
        .cylinder([7., -4., 73.], 1, 5., 8., COPPER)
}

// Observation theatre. The hand-painted number stays legible when all
// four culture tanks are broken and the panel goes dark.
fn theatre() -> Model {
    let lab = super::super::institute::PANELLED;
    let green = textured(JADE, Texture::Glowing);
    let mut m = Model::new()
        .cuboid([-115., -7., 0.], [115., 8., 140.], lab)
        .cuboid([-104., 8., 39.], [104., 10., 123.], BLACK)
        .cuboid([-18., 10., 37.], [18., 26., 128.], lab)
        .cuboid([-19., 26., 86.], [19., 28., 114.], STEEL)
        .cuboid([-119., -9., 121.], [119., 29., 133.], lab)
        .cuboid([-118., 9., 60.], [118., 40., 65.], IRONWORK)
        .cuboid([-116., 36., 59.], [116., 41., 62.], TRIM);
    for (x, digit) in [(-14., 0), (2., 9)] {
        let mask = crate::art::raster::DIGITS[digit];
        for i in 0..15 {
            if mask & (1 << (14 - i)) != 0 {
                let x = x + (i % 3) as f32 * 4.;
                let z = 106. - (i / 3) as f32 * 4.;
                m = m.cuboid([x, 28., z], [x + 4., 29., z + 4.], green);
            }
        }
    }
    for side in [-1., 1.] {
        let x = 107. * side;
        m = m
            .cylinder([x, 12., 0.], 2, 5., 121., STEEL)
            .cylinder([x, 12., 23.], 2, 6., 6., green)
            .cylinder([x, 12., 107.], 2, 6., 6., green);
        for col in 0..4 {
            let x = side * (31. + col as f32 * 19.);
            m = m
                .cuboid([x - 9., 10., 82.], [x + 9., 12., 117.], plain(GLASS))
                .cuboid(
                    [x - 7., 12., 97.],
                    [x + 7., 14., 109.],
                    if col == 2 { HOT } else { green },
                )
                .cuboid([x - 8., 13., 80.], [x + 8., 22., 92.], lab)
                .cuboid(
                    [x - 9., 23., 79.],
                    [x + 8., 24., 119.],
                    textured(GLASS, Texture::Pane(5)),
                )
                .cuboid([x - 8., 24., 116.], [x + 8., 26., 119.], COLD)
                .cuboid([x - 9., 21., 78.], [x - 7., 27., 121.], IRONWORK)
                .cuboid([x - 8., 12., 70.], [x + 8., 26., 77.], TRIM);
        }
    }
    for x in [-93., -47., 0., 47., 93.] {
        m = m
            .cuboid([x - 3., 9., 118.], [x + 3., 98., 125.], STEEL)
            .cuboid([x - 2., 91., 101.], [x + 2., 98., 121.], STEEL);
    }
    m.cuboid([-104., 90., 96.], [104., 99., 102.], TRIM).cuboid(
        [-104., 92., 93.],
        [104., 97., 96.],
        BLACK,
    )
}

fn scanner() -> Model {
    let mut m = Model::new()
        .cylinder([0., 0., 0.], 2, 10., 14., TRIM)
        .cylinder([0., 0., -3.], 2, 8., 5., COLD)
        .cuboid([-18., -6., 11.], [18., 6., 22.], SLATE)
        .cuboid([-10., -4., 22.], [10., 4., 29.], IRONWORK)
        .cuboid([-6., 6., 15.], [6., 7., 19.], HOT);
    for side in [-1., 1.] {
        let x = side * 16.;
        m = m
            .capsule([x, 0., 16.], [x * 1.8, 0., 6.], 3.8, TRIM)
            .capsule([x * 1.8, 0., 6.], [x * 1.28, 1., -8.], 2., COPPER)
            .ellipsoid([x * 1.8, 0., 6.], [4.8; 3], STEEL)
            .capsule([x * 1.28, 1., -8.], [x * 0.95, 1., -13.], 1.4, COLD);
    }
    m
}
