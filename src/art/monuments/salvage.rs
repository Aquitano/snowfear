//! Strike the black and yellow strap. The contents, and what they do
//! when released, come from the workshop on that particular street.

use super::*;

const DARK: Material = plain(COAL);
const IVORY: Material = plain(PAPER);
const ENAMEL: Material = plain(TEAL);
const GREEN_GLASS: Material = textured(JADE, Texture::Glowing);
const BLUE: Material = textured(AZURE, Texture::Glowing);
const UV: Material = textured(VIOLET, Texture::Glowing);
const WAX: Material = plain([0x4c0d15, 0x95222a, 0xe84531, 0xf97144, 0xffc16a]);
const FLASH: Material = textured(LEMON, Texture::Glowing);

pub(super) fn equipment(stop: Stop) -> Model {
    let base = Model::new()
        .outlined()
        .shadow([0., 0.], [10., 9.])
        .cuboid([-7., -7., 0.], [7., 7., 3.], IRONWORK)
        .cuboid([-7.6, -7.6, 3.], [7.6, 7.6, 6.], DARK);
    use Stop::*;
    let mut m = match stop {
        Halt => grate(base),
        ColdStore => bottles(base),
        Yard => reel(base),
        Signals => induction(base),
        Pit => powder(base),
        Village => cask(base),
        Glasshouse => nursery(base),
        Timber => logs(base),
        Lake => net(base),
        Camp => flares(base),
        Post => fan(base),
        Express => kite(base),
        Parking => wheels(base),
        Boulevard => projector(base),
        TowerBlock => arcade(base),
        IceShelf => shards(base),
        Caravan => lantern(base),
        DrillCamp => plunger(base),
        Laboratory => lens(base),
        Array => aerial(base),
        Ward => mask(base),
        _ => unreachable!("only the districts have salvage"),
    };
    for edge in [-6., -1., 4.] {
        m = m
            .capsule([edge, 7.65, 3.6], [edge + 2., 7.65, 5.4], 0.87, FLASH)
            .capsule([7.65, edge, 3.6], [7.65, edge + 2., 5.4], 0.87, FLASH);
    }
    m
}

// Cast-iron grate with firebrick cheeks. One side is missing a bar.
fn grate(mut m: Model) -> Model {
    let clay = textured(BRICK, Texture::Bricks);
    m = m
        .cuboid([-6., -6., 6.], [6., 6., 14.], HOT)
        .cuboid([-7., -7., 6.], [7., -4., 17.], clay)
        .cuboid([-7., -7., 6.], [-4., 7., 17.], clay)
        .cuboid([4., 4., 6.], [7., 7., 17.], clay);
    for i in [-4., -1., 2.] {
        m = m
            .cuboid([i, 6., 6.], [i + 1.3, 7., 16.], IRONWORK)
            .ellipsoid([i, i + 2., 14.], [3.3, 2.4, 2.1], DARK);
        if i != -1. {
            m = m.cuboid([6., i, 6.], [7., i + 1.3, 16.], IRONWORK);
        }
    }
    m.cuboid([-8., -8., 16.], [8., 8., 18.], IRONWORK)
        .cylinder([-1., -1., 18.], 2, 5.4, 1., COPPER)
        .cylinder([-1., -1., 19.], 2, 4.2, 0.7, HOT)
}

fn bottles(mut m: Model) -> Model {
    for (x, y, h, coat) in [(-2., -2., 22., ENAMEL), (3.4, 3.4, 15., plain(RIME))] {
        m = m
            .cylinder([x, y, 5.6], 2, 4.2, h - 5., coat)
            .ellipsoid([x, y, h], [4.2, 4.2, 3.8], coat)
            .cylinder([x, y, h - 4.], 2, 4.45, 1.9, BLUE)
            .cylinder([x, y, h + 2.], 2, 1.7, 3.4, COPPER)
            .cylinder([x, y, h + 5.], 2, 2.8, 1.4, WAX);
    }
    m.capsule([-2., -2., 26.], [-6., 4., 25.], 1., COPPER)
        .cylinder([-6., 3.4, 25.], 1, 3., 2., IRONWORK)
        .cylinder([-6., 5.4, 25.], 1, 2.2, 0.8, IVORY)
        .capsule([3.4, 3.4, 18.], [8., 3.4, 18.], 1.3, COPPER)
}

// A wound coil, with a bright edge and a hole down its axis.
fn reel(mut m: Model) -> Model {
    for i in 0..5 {
        let x = -6. + i as f32 * 2.4;
        m = m.cylinder(
            [x, 0., 13.],
            0,
            7.,
            2.3,
            if i == 2 { FRAME } else { plain(PALE) },
        );
    }
    for (r, coat) in [
        (7., IRONWORK),
        (6., plain(RIME)),
        (4.5, ENAMEL),
        (3.6, COPPER),
        (2.6, DARK),
    ] {
        m = m.cylinder([6., 0., 13.], 0, r, 0.3 + (7. - r) * 0.28, coat);
    }
    m.cuboid([-7., -8., 6.], [7., -5., 9.], OAK)
        .cuboid([-7., 5., 6.], [7., 8., 9.], OAK)
        .capsule([-7., 0., 20.], [7., 0., 20.], 1., FRAME)
}

fn induction(mut m: Model) -> Model {
    for (x, y, h) in [(-3., -3., 23.), (3., 3., 17.)] {
        m = m.cylinder([x, y, 5.5], 2, 3.7, h - 6., IRONWORK);
        for i in 0..4 {
            m = m.cylinder(
                [x, y, 7. + i as f32 * (h - 8.) / 4.],
                2,
                4.,
                1.4,
                GREEN_GLASS,
            );
        }
        m = m
            .cylinder([x, y, h - 1.], 2, 4.6, 1.8, COPPER)
            .cylinder([x, y, h], 2, 1.4, 4., COPPER)
            .ellipsoid([x, y, h + 4.], [2.3; 3], LIGHT);
    }
    m.capsule([-3., -3., 27.], [1., 2., 25.], 0.66, GREEN_GLASS)
        .capsule([1., 2., 25.], [3., 3., 21.], 0.66, GREEN_GLASS)
}

fn powder(mut m: Model) -> Model {
    for x in [-4., 0., 4.] {
        for y in [-4., 0., 4.] {
            let top = 18. + (x - y) * 0.33;
            m = m.cylinder([x, y, 5.4], 2, 1.96, top - 5., WAX).cylinder(
                [x, y, top],
                2,
                1.95,
                1.,
                IVORY,
            );
        }
    }
    m.cuboid([-6.3, -6.3, 8.], [6.3, 6.3, 10.], plain(LEATHER))
        .cuboid([-6.3, -6.3, 13.], [6.3, 6.3, 15.], plain(LEATHER))
        .capsule([0., 0., 18.], [-2., 0., 24.], 0.9, DARK)
        .capsule([-2., 0., 24.], [2., 4., 23.], 0.9, DARK)
        .ellipsoid([2., 4., 23.], [1.6; 3], HOT)
}

fn cask(mut m: Model) -> Model {
    let slats = textured(WOOD, Texture::Planks(0, 3.3));
    m = m
        .cylinder([0., 0., 5.], 2, 6.6, 15., slats)
        .cylinder([0., 0., 20.], 2, 7., 1.4, IRONWORK)
        .cylinder([0., 0., 21.], 2, 5.6, 0.6, GREEN_GLASS);
    for z in [8., 16.] {
        m = m.cylinder([0., 0., z], 2, 7., 1.4, COPPER);
    }
    m.capsule([-5., -3., 22.], [3., 5., 22.], 1.3, slats)
        .cylinder([0., 5., 13.], 1, 1.8, 4., COPPER)
        .capsule([0., 9., 13.], [0., 9., 9.], 1.1, GREEN_GLASS)
        .ellipsoid([0., 9., 7.], [1.1, 1.1, 1.6], GREEN_GLASS)
}

fn nursery(mut m: Model) -> Model {
    m = m.cuboid([-7., -7., 5.7], [7., 7., 11.], OAK).cuboid(
        [-6., -6., 11.],
        [6., 6., 12.],
        plain(SOIL),
    );
    for (x, y, z) in [(0., -4., 23.), (-3., 2., 18.), (3., 4., 16.), (4., 0., 19.)] {
        m = m
            .capsule([x, y, 11.], [x, y, z], 0.7, plain(GREEN))
            .capsule([x, y, z - 4.], [x - 3., y, z - 2.], 1.4, plain(LEAF))
            .capsule([x, y, z - 3.], [x + 3., y, z - 1.], 1.4, plain(LEAF))
            .ellipsoid([x, y, z], [2.8, 2.8, 2.1], GREEN_GLASS)
            .ellipsoid([x, y, z + 1.6], [1.5; 3], LIGHT);
    }
    m
}

fn logs(mut m: Model) -> Model {
    for (y, z) in [
        (-4.3, 8.2),
        (0., 8.2),
        (4.3, 8.2),
        (-2.2, 12.4),
        (2.2, 12.4),
        (0., 16.6),
    ] {
        m = m
            .cylinder([-7., y, z], 0, 2.45, 14., OAK)
            .cylinder([7., y, z], 0, 1.94, 0.5, IVORY)
            .cylinder([7.5, y, z], 0, 1., 0.4, plain(WOOD));
    }
    for x in [-4., 4.] {
        for s in [-1., 1.] {
            m = m
                .capsule([x, s * 7., 8.], [x, s * 2., 18.5], 0.98, plain(RED))
                .capsule([x, s * 2., 18.5], [x, 0., 19.], 1., WAX);
        }
    }
    m
}

// Diamond mesh, two cork floats and a folded harpoon.
fn net(mut m: Model) -> Model {
    m = m.cuboid([-6., -5., 6.], [6., 5., 15.], ENAMEL);
    for i in -1..=1 {
        let x = i as f32 * 4.;
        for s in [-1., 1.] {
            m = m
                .capsule([x - 2. * s, 5.4, 6.], [x + 2. * s, 5.4, 15.], 0.72, IVORY)
                .capsule([6.4, x - 2. * s, 6.], [6.4, x + 2. * s, 15.], 0.72, IVORY);
        }
    }
    m.capsule([-6., 1., 15.], [5., 0., 16.], 1.4, OAK)
        .ellipsoid([-3., 2., 17.], [2.7; 3], WAX)
        .ellipsoid([3., 3., 17.], [2.7; 3], LIGHT)
        .capsule([1., -5., 6.], [-5., -5., 26.], 0.85, COPPER)
        .capsule([-5., -5., 26.], [-1., -5., 22.], 1., EDGE)
}

fn flares(mut m: Model) -> Model {
    m = m
        .cuboid([-7., -6., 6.], [7., 6., 12.], WAX)
        .cuboid([-7., -7., 12.], [7., -5., 20.], PAINT)
        .cuboid([-6., -5., 12.], [6., 5., 13.], DARK);
    for y in [-2.4, 2.4] {
        for x in [-4., 0., 4.] {
            let z = 18. - x * 0.48 - y * 0.3;
            m = m
                .cylinder([x, y, 13.], 2, 1.8, z - 13., plain(BRASS))
                .cylinder([x, y, z], 2, 1.8, 1.8, WAX)
                .cylinder([x, y, z + 1.8], 2, 1.4, 0.8, LIGHT);
        }
    }
    m.cuboid([-3., 6., 8.], [3., 6.6, 10.], IVORY)
}

fn fan(mut m: Model) -> Model {
    m = m
        .cylinder([0., -5., 15.], 1, 7.9, 8., IRONWORK)
        .cylinder([0., 3., 15.], 1, 8.1, 1.5, FRAME)
        .cylinder([0., 4.5, 15.], 1, 6.9, 0.7, DARK);
    for i in 0..4 {
        let [x, z] = circle(i, 4);
        m = m.capsule(
            [x, 5.5, 15. + z],
            [x * 5. + z * 1.6, 5.5, 15. + z * 5. - x * 1.6],
            1.8,
            plain(RIME),
        );
    }
    m.cylinder([0., 5., 15.], 1, 2.1, 2.5, HOT)
        .cuboid([-5., -6., 20.], [5., 0., 23.], ENAMEL)
        .capsule([-3., -4., 23.], [-3., -4., 29.], 0.9, COPPER)
        .capsule([-3., -4., 29.], [5., -1., 28.], 1.5, WAX)
}

// A folded canvas signal kite strapped to a mail pannier.
fn kite(mut m: Model) -> Model {
    m = m
        .cuboid([-6., -6., 6.], [6., 6., 13.], plain(LEATHER))
        .cuboid([-4., 5.5, 8.], [4., 6.5, 12.], IVORY);
    for s in [-1., 1.] {
        m = m
            .capsule([0., 7., 9.], [4. * s, 7., 12.], 0.66, plain(RED))
            .capsule([0., 0., 11.], [s * 7., 0., 22.], 1., COPPER)
            .capsule([s * 7., 0., 22.], [0., 0., 28.], 1., COPPER);
    }
    for z in 0..7 {
        let w = if z < 4 {
            z as f32 * 1.5
        } else {
            (7 - z) as f32 * 1.75
        };
        let stripe = match z {
            1 | 4 => LIGHT,
            3 | 5 => ENAMEL,
            _ => WAX,
        };
        let h = 14. + 2. * z as f32;
        m = m.capsule([-w, 0., h], [w, 0., h], 1.45, stripe);
    }
    m.capsule([0., 1.8, 13.], [0., 1.8, 28.], 0.8, IVORY)
}

// Spring-loaded bogie and the brake lever pointing back to the track.
fn wheels(mut m: Model) -> Model {
    for s in [-1., 1.] {
        for x in [-4., 4.] {
            m = m
                .cylinder([x, s * 5. - 1., 10.], 1, 3.8, 2., IRONWORK)
                .cylinder([x, s * 5. - 1.4, 10.], 1, 2.4, 2.8, WAX)
                .cylinder([x, s * 5. - 1.65, 10.], 1, 1.3, 3.3, COPPER);
        }
    }
    m.cuboid([-7., -4., 10.], [7., 4., 14.], ENAMEL)
        .cuboid([-6., -3., 14.], [6., 3., 15.], IVORY)
        .capsule([0., 0., 14.], [-5., 0., 23.], 1., COPPER)
        .cylinder([-5., -5., 23.], 1, 1.5, 10., WAX)
        .cylinder([7., 0., 13.], 0, 2.5, 1.6, LIGHT)
}

fn projector(mut m: Model) -> Model {
    m = m
        .cuboid([-6., -4., 7.], [5., 5., 16.], IRONWORK)
        .cylinder([4., 0., 13.], 0, 3.8, 4., COPPER)
        .cylinder([8., 0., 13.], 0, 3., 0.9, textured(FLARE, Texture::Glowing));
    for x in [-5., 4.] {
        m = m.cylinder([x, -1., 20.], 1, 4.5, 3.5, EDGE).cylinder(
            [x, 2.6, 20.],
            1,
            1.3,
            0.6,
            COPPER,
        );
        for n in 0..4 {
            let [u, v] = circle(n, 4);
            m = m.cylinder([x + u * 2.7, 2.5, 20. + v * 2.7], 1, 0.92, 0.96, DARK);
        }
    }
    m.cuboid([-4., 5., 10.], [1., 5.4, 12.], IVORY)
}

// A fuse board, two gone dark.
fn arcade(mut m: Model) -> Model {
    m = m
        .cuboid([-6., -5., 6.], [6., 6., 25.], ENAMEL)
        .cuboid([-6.5, -6., 24.], [6.5, 6.5, 26.], WAX)
        .cuboid([-5., 5.9, 11.], [5., 6.5, 23.], DARK)
        .cuboid([-5., 6.5, 20.], [5., 6.7, 22.], HOT)
        .cuboid([-4., 6., 7.], [4., 6.6, 8.5], COPPER);
    for x in [-3., 0., 3.] {
        for z in [13., 17.] {
            m = m.cylinder(
                [x, 6.5, z],
                1,
                1.27,
                0.9,
                if x == 0. { plain(RED) } else { LIGHT },
            );
        }
    }
    for i in [9., 14., 19.] {
        m = m.cuboid([6., -4., i], [6.7, 5., i + 2.], COPPER);
    }
    m
}

fn shards(mut m: Model) -> Model {
    for (x, y, z) in [(0., 0., 28.), (3., -4., 17.), (-4., 2., 20.), (3., 3., 15.)] {
        let bias = x * 0.68;
        m = m
            .turned(
                [x, y, 5.8],
                &[[3., 3., 0.], [3.8, 3.8, z - 10.], [0.15, 0.15, z - 5.]],
                CRYSTAL,
            )
            .capsule([x, y + 2., 7.], [x + bias, y + 2., z - 2.], 1.2, BLUE);
    }
    m.cuboid([-8., -6., 6.], [8., 6., 8.], SLATE)
}

// The caravan cooks over a rectangular wick stove.
fn lantern(mut m: Model) -> Model {
    m = m
        .cuboid([-6., -5., 6.], [6., 5., 10.], PAINT)
        .cuboid([-5., -4., 10.], [5., 4., 18.], HOT)
        .cuboid([-6., -5., 18.], [6., 5., 20.], IRONWORK)
        .cylinder([0., 0., 20.], 2, 3.4, 2.4, COPPER)
        .capsule([-6., 0., 24.], [6., 0., 24.], 0.9, IRONWORK);
    for s in [-1., 1.] {
        m = m
            .capsule([s * 6., 0., 18.], [s * 6., 0., 24.], 0.88, IRONWORK)
            .cuboid([s * 4. - 1., -5., 9.], [s * 4. + 1., 5., 19.], COPPER);
    }
    m.cuboid([-2., 4., 11.], [2., 4.6, 16.], LIGHT)
}

fn plunger(mut m: Model) -> Model {
    m = m
        .cuboid([-6., -5., 6.], [6., 5., 15.], ENAMEL)
        .cuboid([-7., -6., 14.], [7., 6., 16.], plain(RIME))
        .cylinder([0., 0., 16.], 2, 1.7, 9., plain(PALE))
        .cylinder([-6., 0., 25.], 0, 1.5, 12., WAX);
    for x in [-3., 0., 3.] {
        m = m.cylinder([x, 5., 10.], 1, 1.2, 1.3, BLUE);
    }
    m.capsule([5., 1., 18.], [8., 6., 7.], 1., plain(RED))
}

// The counterweight holds the two halves of the lens apart.
fn lens(mut m: Model) -> Model {
    m = m
        .cylinder([0., 0., 6.], 2, 5.9, 2.4, plain(LINING))
        .ellipsoid([0., 0., 18.], [4.3; 3], UV)
        .ellipsoid([1.5, 2., 18.], [3.2; 3], DARK);
    for s in [-1., 1.] {
        m = m
            .capsule([0., 0., 8.], [s * 7., 0., 13.], 1.6, COPPER)
            .capsule([s * 7., 0., 13.], [s * 7., 0., 21.], 1.6, IRONWORK)
            .capsule([s * 7., 0., 21.], [s * 3., 0., 26.], 1.6, COPPER)
            .ellipsoid([s * 3., 0., 26.], [1.8; 3], UV);
    }
    m
}

fn aerial(mut m: Model) -> Model {
    m = m
        .cuboid([-6., -6., 6.], [6., 6., 13.], IRONWORK)
        .cuboid([-6.5, -6.5, 12.], [6.5, 6.5, 14.], ENAMEL)
        .cuboid([-4., 6., 8.], [3., 6.5, 11.], GREEN_GLASS)
        .cylinder([0., 0., 14.], 2, 1.3, 9., plain(PALE))
        .capsule([-7., 0., 20.], [7., 0., 26.], 1., COPPER);
    for i in 0..4 {
        let w = 7. - i as f32;
        let x = 4. * i as f32 - 6.;
        let z = 21. + i as f32 * 1.7;
        m = m
            .capsule([x, -w, z], [x, w, z], 0.87, plain(RIME))
            .ellipsoid([x, w, z], [1.2; 3], GREEN_GLASS);
    }
    m
}

fn mask(mut m: Model) -> Model {
    m = m
        .cuboid([-7., -6., 6.], [7., 6., 9.], ENAMEL)
        .cylinder([-3., -2., 9.], 2, 3.8, 13., plain(LINING))
        .cylinder([-3., -2., 11.], 2, 4., 8., UV)
        .cylinder([-3., -2., 22.], 2, 2., 3., COPPER)
        .capsule([-3., -2., 25.], [3., 0., 27.], 1., DARK)
        .capsule([3., 0., 27.], [4., 4., 17.], 1., DARK)
        .ellipsoid([3., 4., 13.], [4.4, 3.6, 5.1], plain(RIME));
    for x in [1., 5.] {
        m = m.ellipsoid([x, 6.8, 14.], [1.5, 1.4, 1.6], DARK);
    }
    m.cylinder([3., 6., 11.], 1, 1.9, 3., ENAMEL)
        .cylinder([3., 9., 11.], 1, 1.4, 0.68, UV)
}

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for frame in 0..4 {
        models.push((Look::Bloom(frame), bloom(frame)));
        for heading in 0..4 {
            for land in [Land::Works, Land::Woods, Land::City] {
                models.push((
                    Look::Roller(land, frame, heading),
                    roller(land, frame, heading),
                ));
            }
        }
    }
    for stop in [
        Stop::Pit,
        Stop::DrillCamp,
        Stop::Express,
        Stop::Camp,
        Stop::Laboratory,
        Stop::Caravan,
        Stop::Halt,
    ] {
        let m = Model::new().outlined();
        let kind = match stop {
            Stop::Pit | Stop::DrillCamp => {
                let fuse = if stop == Stop::Pit { WAX } else { BLUE };
                m.cylinder([-6., 0., 3.], 0, 2.4, 12., fuse)
                    .cylinder([-5., 4., 3.], 0, 2.4, 11., fuse)
                    .cylinder([-7., 2., 6.], 0, 2.4, 12., fuse)
                    .cylinder([-1., 2., 4.], 0, 5., 2., DARK)
                    .capsule([0., 2., 8.], [3., 3., 12.], 0.8, plain(LEATHER))
            }
            Stop::Express => kite(m),
            Stop::Camp => {
                m.cylinder([0., 0., 0.], 2, 1.8, 10., WAX)
                    .cylinder([0., 0., 9.], 2, 2., 4., LIGHT)
            }
            Stop::Laboratory => {
                m.ellipsoid([0., 0., 0.], [8.; 3], UV)
                    .ellipsoid([1., 1., 0.4], [7.6; 3], DARK)
            }
            Stop::Caravan | Stop::Halt => {
                let mut m = m.ellipsoid([0., 0., 0.4], [7., 7., 1.9], DARK);
                for i in 0..7 {
                    let [x, y] = circle(i, 7);
                    let h = [5., 3., 4.5][i % 3];
                    m = m
                        .capsule([x * 4., y * 4., 2.], [x * 2., y * 2., h], 1.6, HOT)
                        .ellipsoid([x * 5., y * 5., 2.], [1.5; 3], IRONWORK);
                }
                m
            }
            _ => unreachable!(),
        };
        models.push((Look::Released(stop), kind));
    }
}

// One catch releases a drum, a tied bundle of logs or an old wheelset.
// The axle runs across the direction of travel.
fn roller(land: Land, frame: u8, heading: u8) -> Model {
    let dir = Vec2::from_angle(TAU * heading as f32 / 8.);
    let at = |x: f32, y: f32, z: f32| (dir * x + dir.perp() * y).extend(6.6 + z);
    let mut m = Model::body().outlined().shadow([0., 0.], [8., 8.]);
    let spin = frame as usize;
    if land == Land::Woods {
        for i in 0..4 {
            let [u, v] = circle(i * 4 + spin, 16);
            let log = |y| at(u * 3.4, y, v * 3.4);
            m = m.capsule(log(-7.), log(7.), 2.75, OAK);
            for s in [-1., 1.] {
                m = m.ellipsoid(log(s * 8.6), [1.9; 3], IVORY);
            }
        }
        m = m.ellipsoid(at(0., 0., 0.), [6.1; 3], plain(LEATHER));
    } else {
        let steel = land == Land::Works;
        m = m.capsule(
            at(0., -4., 0.),
            at(0., 4., 0.),
            if steel { 6.5 } else { 2.4 },
            IRONWORK,
        );
        for s in [-1., 1.] {
            m = m
                .ellipsoid(
                    at(0., s * 5., 0.),
                    [6.3; 3],
                    if steel { plain(PALE) } else { plain(IRON) },
                )
                .ellipsoid(
                    at(0., s * 8.2, 0.),
                    [4.3; 3],
                    if steel { ENAMEL } else { WAX },
                )
                .ellipsoid(
                    at(0., s * 11.3, 0.),
                    [2.; 3],
                    if steel { DARK } else { COPPER },
                );
            for i in 0..3 {
                let [u, v] = circle(i * 4 + spin, 12);
                m = m.capsule(
                    at(u * 2., s * 11.7, v * 2.),
                    at(u * 4., s * 10.8, v * 4.),
                    0.86,
                    FLASH,
                );
            }
        }
    }
    m
}

// The same plant that was under the glass in the grafting beds.
fn bloom(frame: u8) -> Model {
    let mut m = Model::new();
    for i in 0..5 {
        let [x, y] = circle(i, 5);
        let stage = (frame as f32 * 1.35 - (i % 2) as f32).clamp(0., 3.);
        let h = 3. + stage * (3. + i as f32 * 0.43);
        let root = [x * 4., y * 4., 0.];
        let head = [x * 9., y * 9., h];
        m = m.capsule(root, head, 0.85, plain(GREEN)).capsule(
            [x * 6., y * 6., h * 0.28],
            [x * 10. - y * 3., y * 10. + x * 3., h * 0.51],
            1.74,
            plain(LEAF),
        );
        for n in 0..5 {
            let [u, v] = circle(n, 5);
            m = m.capsule(
                head,
                [
                    head[0] + u * stage,
                    head[1] + v * stage,
                    h + 2. - stage * 0.85,
                ],
                1.46,
                if i % 2 == 0 { GREEN_GLASS } else { IVORY },
            );
        }
        m = m.ellipsoid([head[0], head[1], h + 1.6], [1.75; 3], LIGHT);
    }
    m
}

#[test]
fn each_street_surrenders_a_different_piece_of_equipment() {
    let mut pictures = std::collections::HashSet::new();
    for stamp in crate::expedition::album::STAMPS {
        let (picture, _) = equipment(stamp.stop).draw();
        assert!(pictures.insert(picture.data.unwrap()), "{:?}", stamp.stop);
    }
}
