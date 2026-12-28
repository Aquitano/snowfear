//! Eleven working buildings on the same three-by-three foundation.
//! Leave the iron striker on the near corner clear in every view.

use super::*;

const COAL_DUST: Material = plain(COAL);
const ICE_CAP: Material = plain(SNOW);
const TILE: Material = textured(PALE, Texture::Plates(6., 4.));
const GILT: Material = plain(OCHRE);
const GLOW_PINK: Ramp = [0x591e42, 0x9c3059, 0xf64f80, 0xff85ad, 0xffc7cf];
const TURQUOISE: Ramp = [0x0f474c, 0x207477, 0x28adab, 0x59dcc8, 0xbdffdf];
const AMBER: Ramp = [0x622810, 0x953411, 0xd66b19, 0xffa62b, 0xffeb84];
const CANDLE: Ramp = [0x722422, 0xbd4130, 0xec6d44, 0xffad6a, 0xffdfaf];

pub(super) fn glass(kind: Shelter, hot: bool) -> Material {
    if !hot {
        return FROST;
    }
    let ramp = match kind {
        Forge => EMBER,
        Lathe => TURQUOISE,
        ColdRoom => AZURE,
        Shunter => LAMPLIGHT,
        Kiln => FLARE,
        Apiary => AMBER,
        TeaHouse => CANDLE,
        Kitchen => LEMON,
        Kiosk => GLOW_PINK,
        Baths => TURQUOISE,
        Incubator => VIOLET,
    };
    textured(ramp, Texture::Glowing)
}

pub(super) fn finish(m: Model, kind: Shelter, hot: bool) -> Model {
    let light = glass(kind, hot);
    match kind {
        Forge => smithy(m, light),
        Lathe => machine_shop(m, light),
        ColdRoom => compressor(m, light),
        Shunter => sidetrack(m, light),
        Kiln => charcoal(m, light),
        Apiary => orchard(m, light),
        TeaHouse => cafe(m, light),
        Kitchen => field_tent(m, light),
        Kiosk => news(m, light, hot),
        Baths => tiles(m, light),
        Incubator => nursery(m, light),
    }
}

// A stepped brick flue built up to meet the chimney. Two shoes on
// hooks, one cooling in the trough and the fourth under the hammer.
fn smithy(mut m: Model, fire: Material) -> Model {
    for z in [25., 33., 42., 53.] {
        let w = if z > 40. { 11.7 } else { 17. };
        let lip = if z > 40. { -1. } else { 1. };
        m = m.cuboid(
            [-20., -w, z],
            [lip, w, z + 2.3],
            if z > 52. { EDGE } else { IRONWORK },
        );
    }
    for p in [-11., -6., -1., 4., 9.] {
        m = m.cuboid([1., p, 10.], [3.3, p + 1.4, 22.], COAL_DUST);
    }
    m = m
        .cuboid([-21., -23., 1.], [23., -19., 33.], BRICK)
        .cuboid([-22., -24., 32.], [24., -16., 36.], EDGE)
        .cuboid([-22., -24., 36.], [24., -17., 38.], ICE_CAP)
        .cuboid([4., -20., 34.], [20., -17., 40.], BLACK)
        .cuboid([7., -17., 36.], [18., -16., 38.], fire)
        .capsule([7., -17., 31.], [20., -17., 31.], 1.3, COPPER);
    for x in [9., 14., 19.] {
        m = m.capsule([x, -17., 32.], [x, -17., 21.], 1., GILT).cuboid(
            [x - 1.6, -18., 20.],
            [x + 1.6, -15., 24.],
            IRONWORK,
        );
    }
    for (x, y, z, mat) in [(12., 4., 10., EDGE), (13., -11., 17., fire)] {
        m = m
            .capsule([x - 3., y + 2., z], [x - 3., y - 2., z], 1.1, mat)
            .capsule([x - 3., y - 2., z], [x + 3., y - 2., z], 1.1, mat)
            .capsule([x + 3., y - 2., z], [x + 3., y + 2., z], 1.1, mat);
    }
    m
}

// A pulley carries power down from the overhead shaft. The belt goes
// past the lamp to the spindle, where the wheel is being turned.
fn machine_shop(mut m: Model, light: Material) -> Model {
    for x in [-20., 18.] {
        m = m
            .cuboid([x, -22., 0.], [x + 4., -18., 60.], ENAMEL)
            .cuboid([x - 1., -23., 6.], [x + 5., -16., 18.], FRAME)
            .capsule([x + 2., -19., 35.], [x + 2., -4., 53.], 1.6, IRONWORK);
    }
    m = m
        .cuboid([-22., -20., 14.], [20., -18., 45.], IRONWORK)
        .cuboid([-23., -23., 56.], [24., -5., 60.], SLATE)
        .cuboid([-23., -23., 60.], [24., -5., 62.], ICE_CAP)
        .cuboid([-7., -12., 52.], [12., -5., 55.], light)
        .cylinder([-23., -6., 52.], 0, 2.1, 46., COPPER)
        .cylinder([15., -5., 51.], 0, 7., 6., FRAME)
        .cylinder([20., -5., 51.], 0, 5., 2., BLACK)
        .cylinder([22., -5., 51.], 0, 1.8, 1.7, light);
    for y in [-12., 2.] {
        m = m.capsule([19., y, 51.], [19., y, 28.], 1.4, BLACK);
    }
    for i in 0..6 {
        let x = -12. + i as f32 * 5.;
        m = m.cuboid([x, -18., 21.], [x + 2.6, -17., 42.], GILT).cuboid(
            [x, -17., 33.],
            [x + 2.6, -16., 38.],
            light,
        );
    }
    m
}

// The lit fan well is visible even from the far door of the cold room.
fn compressor(mut m: Model, light: Material) -> Model {
    m = m
        .cuboid([-2., -21., 37.], [22., -5., 61.], ENAMEL)
        .cuboid([-4., -23., 60.], [23., -3., 63.], ICE_CAP)
        .cylinder([10., -5., 50.], 1, 10.5, 2., IRONWORK)
        .cylinder([10., -3., 50.], 1, 8.5, 1.4, light)
        .cylinder([10., -1.7, 50.], 1, 7.1, 1.6, COAL_DUST)
        .capsule([-20., -16., 39.], [-20., 10., 39.], 1.6, COPPER)
        .capsule([-20., 10., 39.], [14., 10., 39.], 1.6, COPPER);
    for i in 0..5 {
        let z = 40. + i as f32 * 4.;
        m = m.cuboid([21., -19., z], [23., -8., z + 2.], IRONWORK);
    }
    for x in [-17., -9., 5., 12.] {
        let h = if x > 1. { 5. } else { 9. };
        m = m.capsule([x, 15., 36.], [x + 0.7, 15., 36. - h], 1.35, CRYSTAL);
    }
    for x in [-14., -6., 2., 10.] {
        m = m.cuboid([x - 2., 17., 16.], [x + 2., 18., 18.], BLACK);
    }
    m
}

fn sidetrack(mut m: Model, light: Material) -> Model {
    m = m
        .cuboid([-16., -23., 0.], [-10., -18., 69.], PAINT)
        .cuboid([-18., -24., 66.], [-8., -17., 70.], EDGE)
        .cylinder([-13., -18., 61.], 1, 3.8, 4., IRONWORK)
        .cuboid([-21., -20., 47.], [-5., 11., 49.], ICE_CAP)
        .cuboid([-21., 15., 37.], [-3., 17., 39.], COPPER)
        .cuboid([-13., 15., 26.], [-11., 17., 43.], ENAMEL)
        .cuboid([-4., -1., 26.], [-1., 1., 43.], ENAMEL);
    for z in [7., 13., 19., 25.] {
        m = m.cuboid([-21., 16., z], [-12., 18., z + 1.7], EDGE);
    }
    for y in [-10., 9.] {
        m = m
            .cylinder([21., y, 15.], 0, 3.3, 2., BLACK)
            .cylinder([23., y, 15.], 0, 2.3, 1., light);
    }
    for x in [4., 11.] {
        m = m.cylinder([x, 0., 24.], 0, 10.3, 1.8, COPPER);
    }
    m
}

// Snow on a lean-to rack. One of the split branches still carries
// three bright apples.
fn charcoal(mut m: Model, fire: Material) -> Model {
    m = m
        .cuboid([-23., -24., 0.], [-20., 12., 44.], OAK)
        .cuboid([-22., -24., 0.], [20., -21., 39.], BLACK)
        .cuboid([-24., -24., 43.], [-16., 16., 47.], EDGE)
        .cuboid([-24., -24., 47.], [-16., 16., 49.], ICE_CAP)
        .cuboid([15., -20., 0.], [19., -16., 47.], OAK)
        .capsule([17., -19., 38.], [8., -13., 62.], 2.2, BLACK)
        .capsule([9., -13., 58.], [-6., -15., 63.], 1.45, OAK)
        .capsule([8., -13., 57.], [20., -12., 63.], 1.35, OAK)
        .capsule([18., -12., 62.], [24., -11., 64.], 1.35, BONE);
    for (x, z) in [(-3., 59.), (3., 57.), (19., 59.)] {
        m = m
            .capsule([x, -14., z + 3.], [x, -14., z], 0.7, GILT)
            .ellipsoid([x, -14., z - 1.6], [2.65; 3], PAINT)
            .ellipsoid([x, -14., z + 0.5], [1.8, 1.9, 0.7], ICE_CAP);
    }
    for i in 0..5 {
        for j in 0..3 {
            let x = -17. + i as f32 * 7.2 + j as f32 * 1.6;
            let z = 37. + j as f32 * 5.7;
            m = m.cylinder([x, -24., z], 1, 3.8, 12., BLACK).cylinder(
                [x, -12., z],
                1,
                2.7,
                0.7,
                if (i + j) % 3 == 0 { GILT } else { plain(WOOD) },
            );
        }
    }
    for x in [-10., -5., 0.] {
        m = m.cuboid([x, 13., 7.], [x + 1.6, 15., 22.], IRONWORK);
    }
    m = m.cuboid([11., -11., 8.], [18., -4., 26.], IRONWORK);
    for i in 0..3 {
        let z = 12. + i as f32 * 5.;
        m = m.cuboid([17., -10., z], [19., -5., z + 2.], fire);
    }
    m
}

// A comb hanging in the frame left by the beekeeper.
fn orchard(mut m: Model, light: Material) -> Model {
    for x in [-20., 19.] {
        m = m.cuboid([x, -24., 0.], [x + 4., -20., 56.], OAK).capsule(
            [x + 2., -20., 40.],
            [x + 2., 0., 52.],
            1.55,
            GILT,
        );
    }
    m = m
        .cuboid([-23., -24., 55.], [24., -2., 59.], OAK)
        .cuboid([-24., -24., 59.], [24., -2., 62.], ICE_CAP)
        .cuboid([-20., -21., 29.], [22., -19., 54.], GILT);
    for n in 0..3 {
        for i in 0..4 {
            let x = -15. + i as f32 * 9.5 + if n == 1 { 5. } else { 0. };
            let z = 33. + n as f32 * 8.;
            m = m.cylinder([x, -20., z], 1, 4.7, 3., BLACK).cylinder(
                [x, -17., z],
                1,
                3.6,
                1.,
                if i + n == 2 { light } else { FRAME },
            );
        }
    }
    for (x, y, z) in [
        (19., 1., 36.),
        (7., 11., 25.),
        (3., 16., 23.),
        (14., 6., 31.),
    ] {
        m = m.capsule([x - 3., y, 0.], [x, y, z], 0.85, LEAVES);
        for p in 0..5 {
            let [u, v] = circle(p, 5);
            m = m.ellipsoid([x + u * 2.7, y, z + v * 2.7], [1.9, 1.3, 1.9], BONE);
        }
        m = m.ellipsoid([x, y + 1., z], [2.; 3], light);
    }
    m
}

// A little shop sign made of two leaves. Red curtains hang above
// the cups. Snow caught between the battens on the gable.
fn cafe(mut m: Model, light: Material) -> Model {
    m = m
        .cuboid([-22., 17., 0.], [-19., 20., 33.], OAK)
        .cuboid([-24., 17., 31.], [20., 21., 34.], PAINT)
        .cuboid([8., -22., 33.], [11., -19., 70.], OAK)
        .cuboid([4., -23., 68.], [23., -18., 71.], BLACK)
        .cuboid([3., -24., 71.], [24., -17., 73.], ICE_CAP)
        .cuboid([9., -21., 52.], [22., -19., 68.], PAINT)
        .capsule([15., -18., 54.], [15., -18., 64.], 0.86, BONE)
        .capsule([11., -18., 62.], [15., -18., 58.], 1.43, light)
        .capsule([15., -18., 62.], [19., -18., 66.], 1.43, light);
    for (x, len) in [(-19., 6.), (-12., 9.), (-5., 5.), (2., 7.), (9., 6.)] {
        m = m
            .cuboid([x, 18., 31. - len], [x + 6., 19.5, 31.], PAINT)
            .cuboid(
                [x + 1., 19.5, 32. - len],
                [x + 5., 20., 33. - len],
                plain(PAPER),
            );
    }
    for i in 0..4 {
        let y = -21. + i as f32 * 11.;
        m = m.cuboid([17., y, 29.], [21., y + 2., 34.], GILT);
    }
    for x in [-11., 4., 11.] {
        m = m.cuboid([x, 11., 17.], [x + 1., 12., 29.], BLACK);
    }
    m.cuboid([4., 14., 20.], [6., 16., 21.7], plain(RIME))
}

// A canvas awning, the lines that support it and the last of the
// dried herbs. From the path you can see straight into the pot.
fn field_tent(mut m: Model, light: Material) -> Model {
    let cloth = textured(GREEN, Texture::Creased).snowed(0.39);
    for x in [-21., 19.] {
        m = m
            .cuboid([x, -22., 0.], [x + 3., -19., 57.], OAK)
            .cuboid([x, 0., 0.], [x + 3., 3., 46.], OAK)
            .capsule([x + 1., -21., 55.], [x + 1., 2., 45.], 1.5, COPPER);
    }
    for i in 0..6 {
        let y = -23. + i as f32 * 4.;
        let z = 54. - i as f32 * 2.;
        m = m.cuboid([-23., y, z], [23., y + 4., z + 3.], cloth).cuboid(
            [19., y, z + 2.],
            [23., y + 4., z + 4.],
            BONE,
        );
    }
    m = m
        .capsule([-21., -18., 42.], [21., -18., 42.], 0.78, BLACK)
        .cuboid([-1., -19., 50.], [11., -16., 54.], light)
        .cuboid([18., 2., 40.], [23., 4., 45.], PAINT);
    for i in 0..5 {
        let x = -8. + i as f32 * 6.;
        let z = if i % 2 == 0 { 33. } else { 36. };
        m = m
            .capsule([x, -18., 43.], [x, -15., z], 0.8, GILT)
            .ellipsoid(
                [x, -15., z],
                [2.5, 2.5, 4.],
                if i < 2 { PAINT } else { LEAVES },
            );
    }
    for (x, y) in [(-5., -9.), (-2., -3.), (2., -6.), (-4., 2.), (2., 3.)] {
        m = m.ellipsoid(
            [x, y, 31.],
            [1.9, 1.6, 0.85],
            if x > 0. { PAINT } else { LEAVES },
        );
    }
    m
}

// An oversized broadsheet with a red masthead stands above the piles
// of papers. Its cyan trim comes on with the pink light inside.
fn news(mut m: Model, light: Material, hot: bool) -> Model {
    let edge = if hot {
        textured(AZURE, Texture::Glowing)
    } else {
        FROST
    };
    m = m
        .cuboid([-22., -18., 41.], [9., -15., 69.], ENAMEL)
        .cuboid([-19., -15., 43.], [6., -13., 67.], BONE)
        .cuboid([-18., -13., 61.], [5., -12., 66.], PAINT)
        .cuboid([-17., -13., 50.], [-7., -12., 59.], ENAMEL)
        .cuboid([-23., -19., 68.], [10., -12., 71.], SLATE)
        .cuboid([-20., -12., 68.], [9., -11., 69.5], edge)
        .cuboid([18., -21., 34.], [20., 12., 36.], edge)
        .cuboid([-18., 19., 26.], [17., 22., 28.], edge)
        .cuboid([11., -16., 40.], [15., -12., 58.], ENAMEL);
    for z in [45., 48., 51., 54., 57.] {
        let x = if z > 49. { -4. } else { -17. };
        m = m.cuboid([x, -13., z], [4., -12., z + 1.1], BLACK);
    }
    for i in 0..5 {
        let x = -18. + i as f32 * 6.;
        m = m
            .cuboid([x, 11., 17.], [x + 1.6, 12., 30.], BLACK)
            .ellipsoid([14., -12., 42. + i as f32 * 3.4], [1.6; 3], light);
    }
    m
}

// Mint-green pool with a standing pipe and a diamond tile screen.
fn tiles(mut m: Model, water: Material) -> Model {
    m = m
        .cuboid([-22., -24., 0.], [22., -21., 34.], TILE)
        .cuboid([-24., -24., 0.], [-21., 18., 38.], TILE)
        .cuboid([-24., -24., 37.], [-20., 20., 41.], ICE_CAP)
        .cuboid([-20., -24., 33.], [23., -20., 37.], SLATE)
        .cylinder([-16., -15., 33.], 2, 5., 12., BRICK)
        .cylinder([5., -17., 12.], 2, 2.4, 32., COPPER)
        .cylinder([5., -18., 42.], 1, 2.4, 14., COPPER)
        .cylinder([5., -5., 39.], 2, 3.3, 4., IRONWORK)
        .cylinder([5., -5., 38.], 2, 2.3, 1., water)
        .cuboid([-16., -16., 28.], [-9., -14., 32.], water)
        .cylinder([-13., -16., 30.], 1, 3., 4., FRAME);
    for i in 0..6 {
        let a = -15. + i as f32 * 6.;
        let material = if i % 2 == 1 { ENAMEL } else { water };
        m = m
            .cuboid([a, -21., 26.], [a + 5.3, -20., 31.], material)
            .cuboid([-21., a, 29.], [-20., a + 5.4, 34.], material)
            .cuboid(
                [-21., a, 23.],
                [-20., a + 5.4, 28.],
                if i % 2 == 1 { BONE } else { ENAMEL },
            );
    }
    m
}

// A pair of glass feed tubes on the propagator roof. The cuttings
// grow under violet bars and empty the tubes when the ice thaws.
fn nursery(mut m: Model, light: Material) -> Model {
    for x in [-18., 17.] {
        m = m.cuboid([x, 7., 16.], [x + 2.6, 11., 43.], ENAMEL).cuboid(
            [x, 10., 35.],
            [x + 2.6, 12., 39.],
            light,
        );
    }
    m = m
        .cuboid([-20., -8., 47.], [21., 6., 52.], ENAMEL)
        .cuboid([-17., 7., 43.], [18., 12., 46.], light)
        .cuboid([-21., 8., 12.], [19., 14., 14.], EDGE)
        .cuboid([5., 11., 4.], [16., 13., 12.], FRAME)
        .cuboid([6., 13., 7.], [12., 14., 10.], light)
        .capsule([-15., -11., 55.], [-6., -4., 54.], 1.2, COPPER);
    for (x, z) in [(0., 73.), (13., 65.)] {
        m = m
            .cylinder([x, -3., 51.], 2, 5.9, 4., SLATE)
            .cylinder([x, -3., 55.], 2, 4.7, z - 55., light)
            .cylinder([x, -3., z], 2, 5.6, 3., EDGE)
            .capsule([x, -3., z + 2.], [x, -12., z + 2.], 1.4, COPPER)
            .capsule([x, -12., z + 2.], [x, -12., 47.], 1.4, IRONWORK)
            .capsule([x + 3., 0., 55.], [x + 3., 0., z], 0.7, BONE);
        for d in [0., 3., 6.] {
            m = m.cuboid([x - 3., 1., z - 2. - d], [x, 2., z - 1. - d], BLACK);
        }
    }
    m
}
