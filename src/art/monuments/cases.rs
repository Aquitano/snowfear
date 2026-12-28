//! A case in every district. Keep the two brass bands and square catch
//! visible from the street. On the shelf above them sits something the
//! last owners left behind. See the notes in the station master's album.

use super::*;

const INK: Material = plain(COAL);
const MILK: Material = plain(PAPER);
const ENAMEL: Material = plain(TEAL);
const SNOWCAP: Material = plain(SNOW);
const LEAF_LIGHT: Material = textured(JADE, Texture::Glowing);
const FROST_LIGHT: Material = textured(AZURE, Texture::Glowing);
const UV: Material = textured(VIOLET, Texture::Glowing);

pub(super) fn case(stop: Stop, open: bool) -> Model {
    let (body, trim, shelf) = match stop.land() {
        Land::Works => (IRONWORK, PAINT, EDGE),
        Land::Woods => (OAK, plain(GREEN), plain(WOOD)),
        Land::Waste => (FRAME, plain(LINEN), OAK),
        Land::City => (plain(RED), plain(BRASS), plain(LEATHER)),
        Land::Ice => (SLATE, BONE, CRYSTAL),
        Land::Institute => (plain(LINING), ENAMEL, plain(GLASS)),
    };
    let mut m = Model::new()
        .shadow([0., 0.], [14., 11.])
        .cuboid([-9., -7., 0.], [9., 7., 2.], IRONWORK)
        .cuboid([-10., -8., 2.], [10., 8., 14.], body)
        .cuboid([-10.5, -8.5, 2.], [10.5, 8.5, 4.], COPPER)
        .cuboid([-10.5, -8.5, 11.], [10.5, 8.5, 13.], COPPER)
        .cuboid([-11., -9., 14.], [11., 9., 16.], trim)
        .cuboid([-10., -8., 16.], [10., 8., 17.], shelf);
    if open {
        // The whole front drawer slides out. Leave the brass frame behind.
        m = m
            .cuboid([-7.6, 8., 4.], [7.6, 8.3, 11.], INK)
            .cuboid([10., -5., 4.], [10.3, 5., 11.], INK)
            .cuboid([-7.6, 8., 3.], [7.6, 12., 4.5], body)
            .cuboid([-8., 11., 3.], [8., 12.5, 7.], trim);
    } else {
        for side in [-1., 1.] {
            let x = 7.6 * side;
            m = m.cuboid([x - 1., -8.5, 1.], [x + 1., 8.5, 14.], FRAME);
        }
        m = m
            .cuboid([-9., 8., 9.], [9., 8.9, 11.], LIGHT)
            .cuboid([10., -7., 9.], [10.8, 7., 11.], LIGHT)
            .cuboid([-3., 8.9, 5.], [3., 10., 12.], COPPER)
            .cuboid([-2., 10., 6.], [2., 10.8, 10.], LIGHT)
            .cuboid([10.8, -2., 6.], [11., 2., 12.], LIGHT);
    }
    use Stop::*;
    match stop {
        Halt => boots(m),
        ColdStore => baths(m),
        Yard => spoon(m),
        Signals => signal_lens(m),
        Pit => tea_cage(m),
        Village => ladder(m),
        Glasshouse => seeds(m),
        Timber => spoke(m),
        Lake => tickets(m),
        Camp => pears(m),
        Post => silk(m),
        Express => letters(m),
        Parking => next_train(m),
        Boulevard => film(m),
        TowerBlock => buttons(m),
        IceShelf => tooth(m),
        Caravan => paint(m),
        DrillCamp => core_sample(m),
        Laboratory => bead(m),
        Array => radio(m),
        Ward => paper_stars(m),
        _ => unreachable!("only ordinary districts have a gold case"),
    }
}

// A child's boots drying on a brick ledge. One boot still has its laces.
fn boots(mut m: Model) -> Model {
    m = m
        .cuboid(
            [-9., -8., 17.],
            [9., -2., 26.],
            textured(BRICK, Texture::Bricks),
        )
        .cuboid([-6., -1.9, 19.], [6., -1., 22.], HOT)
        .cuboid([-10., -9., 26.], [10., 0., 28.], EDGE);
    for x in [-4.5, 4.5] {
        m = m
            .cuboid([x - 3., -4., 17.], [x + 3., 7., 19.], INK)
            .ellipsoid([x, 3., 20.], [3.1, 4.7, 2.4], PAINT)
            .cylinder([x, 0., 20.], 2, 3.2, 8., PAINT)
            .cylinder([x, 0., 27.], 2, 3.6, 2., MILK)
            .cylinder([x, 0., 29.], 2, 2., 0.4, INK);
    }
    for z in [22., 24.] {
        m = m.capsule([2.5, 2.8, z], [6.5, 2.8, z + 0.5], 0.7, plain(BRASS));
    }
    m
}

// One open tap, a white basin, the cold tap still frozen solid.
fn baths(mut m: Model) -> Model {
    m = m.ellipsoid([0., 1., 20.], [10., 6.5, 4.], MILK).ellipsoid(
        [0., 1., 22.],
        [8.5, 5., 2.4],
        FROST_LIGHT,
    );
    for x in [-6., 6.] {
        let c = if x < 0. { CRYSTAL } else { COPPER };
        m = m
            .cylinder([x, -5., 16.], 2, 1.9, 17., c)
            .cylinder([x, -5., 32.], 1, 1.7, 6., c)
            .cylinder([x, -4., 30.], 2, 2.6, 2., EDGE)
            .capsule(
                [x - 3., -5., 35.],
                [x + 3., -5., 35.],
                1.,
                if x < 0. { ENAMEL } else { PAINT },
            );
    }
    m.cylinder([-6., 1., 23.], 2, 1.2, 9., plain(RIME))
}

// The factory press and its last bit of polished silver.
fn spoon(mut m: Model) -> Model {
    for x in [-8., 8.] {
        m = m
            .cuboid([x - 1.6, -7., 16.], [x + 1.6, 2., 34.], PAINT)
            .cylinder([x, 0., 31.], 1, 2.2, 3., COPPER);
    }
    for z in [21., 30.] {
        m = m.cylinder([-8., -3., z], 0, 3.8, 16., plain(IRON));
    }
    m.cuboid([-6., -1., 23.], [7., 9., 24.6], INK)
        .capsule([-3., -4., 25.4], [1.5, 6., 25.4], 1., plain(BRASS))
        .ellipsoid([2., 7., 25.4], [3.3, 4.2, 0.9], SNOWCAP)
}

// A green neck still pokes out of the side of the light box.
fn signal_lens(m: Model) -> Model {
    m.cylinder([-4., -3., 17.], 2, 1.7, 18., COPPER)
        .cuboid([-10., -7., 22.], [2., 1., 38.], INK)
        .cuboid([-11., -8., 38.], [3., 5., 39.5], EDGE)
        .cylinder([-4., 0., 30.], 1, 5.8, 2., COPPER)
        .cylinder([-4., 2., 30.], 1, 4.5, 1.6, LEAF_LIGHT)
        .cylinder([0., -3., 30.], 0, 2.3, 8., plain(GREEN))
        .cylinder([7., -3., 30.], 0, 2.7, 1.4, LEAF_LIGHT)
        .cylinder([5., 1., 17.], 2, 3.6, 6., plain(GREEN))
        .cylinder([5., 1., 23.], 2, 2.6, 0.4, INK)
}

fn tea_cage(mut m: Model) -> Model {
    for x in [-8., 8.] {
        for y in [-5., 5.] {
            m = m.cylinder([x, y, 17.], 2, 0.9, 15., COPPER);
        }
        m = m.capsule([x, 0., 33.], [0., 0., 39.], 1., EDGE);
    }
    m.cuboid([-9., -7., 31.], [9., 7., 33.], IRONWORK)
        .cuboid([-7., -4., 30.], [7., 4., 31.], LIGHT)
        .cylinder([-3., -1., 17.], 2, 4.4, 8., PAINT)
        .cylinder([-3., -1., 25.], 2, 4.8, 1., MILK)
        .capsule([0., 0., 20.], [5., 1., 25.], 1.45, ENAMEL)
        .cylinder([6., 4., 17.], 2, 3., 5., MILK)
        .cylinder([6., 4., 22.], 2, 2.2, 0.3, plain(LEATHER))
}

// A slice through the old trunk, with the top rung lost in the grain.
fn ladder(mut m: Model) -> Model {
    m = m
        .cylinder([-2., -2., 16.], 2, 7., 19., plain(DARK_WOOD))
        .cylinder([-2., -2., 35.], 2, 6., 0.6, OAK)
        .cylinder([-2., -2., 35.6], 2, 4., 0.5, plain(DARK_WOOD))
        .cylinder([-2., -2., 36.1], 2, 3., 0.5, plain(WOOD))
        .capsule([3., -2., 26.], [8., -3., 32.], 2.7, OAK);
    for x in [-5., 3.] {
        m = m.capsule([x, 7., 17.], [x, 2., 35.], 1., FRAME);
    }
    for i in 0..4 {
        let y = 6.5 - i as f32 * 1.1;
        let z = 19. + i as f32 * 4.;
        m = m.capsule([-5., y, z], [3., y, z], 0.85, plain(BRASS));
    }
    m.ellipsoid([6., -3., 34.], [4., 5., 2.], plain(LEAF))
        .ellipsoid([8., -1., 33.], [2.5, 2., 1.4], LEAF_LIGHT)
}

// A shelf of labelled tins. The one in front has sprouted.
fn seeds(mut m: Model) -> Model {
    m = m.cuboid([-10., -7., 16.], [10., -1., 23.], OAK);
    for (x, y, z, paint) in [
        (-6., -4., 23., plain(GREEN)),
        (1., -4., 23., PAINT),
        (7., -4., 23., FRAME),
        (-5., 3., 17., ENAMEL),
        (3., 3., 17., PAINT),
    ] {
        m = m
            .cylinder([x, y, z], 2, 3., 7., paint)
            .cylinder([x, y, z + 1.5], 2, 3.1, 3.4, MILK)
            .cylinder([x, y, z + 7.], 2, 3.1, 0.75, COPPER);
    }
    m.cylinder([3., 3., 24.], 2, 2.4, 0.9, INK)
        .capsule([3., 3., 24.5], [4., 3., 35.], 0.65, plain(LEAF))
        .ellipsoid([7., 3., 35.], [4., 2., 1.6], LEAF_LIGHT)
        .ellipsoid([1., 4., 32.], [3.3, 2., 1.7], plain(LEAF))
}

// A wheel on blocks. One pale new spoke among the old ones.
fn spoke(mut m: Model) -> Model {
    for x in [-8., 8.] {
        m = m.cuboid([x - 1.6, -4., 17.], [x + 1.6, 6., 21.], OAK);
    }
    for i in 0..12 {
        let [x, z] = circle(i, 12);
        let [u, v] = circle(i + 1, 12);
        m = m.capsule(
            [x * 9., 0., 27. + z * 9.],
            [u * 9., 0., 27. + v * 9.],
            1.65,
            OAK,
        );
        if i % 2 == 0 {
            m = m.capsule(
                [0., 0., 27.],
                [x * 9., 0., 27. + z * 9.],
                1.1,
                if i == 2 { MILK } else { plain(DARK_WOOD) },
            );
        }
    }
    m.cylinder([0., -3., 27.], 1, 2.5, 6., COPPER)
        .cylinder([0., 3., 27.], 1, 1.5, 1.2, LEAF_LIGHT)
}

fn tickets(mut m: Model) -> Model {
    // Punch and a pair of white ferry tickets, each with a green stripe.
    m = m
        .cuboid([-10., -8., 16.], [10., -1., 29.], ENAMEL)
        .cuboid([-9., -1., 20.], [9., 0., 25.], INK)
        .cuboid([-11., -8., 29.], [11., 1., 31.], OAK)
        .cylinder([-1., -4., 31.], 2, 2.3, 3., COPPER)
        .cuboid([-6., -6., 34.], [4., -2., 36.], PAINT);
    for (x, y) in [(-4.5, 8.), (4.5, 6.)] {
        m = m
            .cuboid([x - 3.5, -1., 21.], [x + 3.5, y, 22.], MILK)
            .cuboid([x - 3.5, y - 1.5, 21.8], [x + 3.5, y, 22.5], LEAF_LIGHT)
            .cylinder([x + 1., y - 3., 22.], 2, 0.7, 0.5, INK);
    }
    m
}

// The one crate whose contents made it here intact.
fn pears(mut m: Model) -> Model {
    for y in [-7., 7.] {
        for z in [17., 22.] {
            m = m.cuboid([-10., y - 0.8, z], [10., y + 0.8, z + 3.], OAK);
        }
    }
    for x in [-9., 9.] {
        m = m.cuboid([x - 1., -7., 17.], [x + 1., 7., 25.], OAK);
    }
    for (y, z) in [(3., 22.), (-3., 26.)] {
        for x in [-5.7, 0., 5.7] {
            m = m
                .ellipsoid([x, y, z], [3.1, 3.1, 3.4], plain(LEMON))
                .ellipsoid([x, y, z + 2.5], [2., 2., 2.5], plain(LEMON))
                .capsule([x, y, z + 4.], [x + 1., y, z + 6.5], 0.65, plain(DARK_WOOD));
        }
    }
    m.ellipsoid([4., -2., 32.], [3.8, 1.8, 1.2], plain(LEAF))
}

fn silk(mut m: Model) -> Model {
    // A roll of embroidered silk hung in loops over the packing frame.
    for x in [-8., 8.] {
        m = m.cylinder([x, -3., 17.], 2, 1., 18., COPPER);
    }
    m = m.cylinder([-9., -3., 34.], 0, 1.5, 18., OAK);
    for i in 0..5 {
        let x = (i - 2) as f32 * 3.1;
        let y = if i % 2 == 0 { -3. } else { -1. };
        let tie = if i == 0 || i == 4 { LIGHT } else { MILK };
        m = m
            .capsule([x, y, 34.], [x, 1., 20.], 1.85, plain(LINEN))
            .capsule([x, 1., 20.], [x, 6., 19.], 1.8, MILK)
            .capsule([x, 5., 20.], [x, 6., 19.], 2., tie);
    }
    m.cuboid([-8., -1., 27.], [8., 2., 29.], PAINT)
}

fn letters(mut m: Model) -> Model {
    // The slot and the red flag face the railway. Two envelopes are
    // left out on the ledge where the mail plane can see them.
    m = m
        .cuboid([-10., -7., 16.], [9., 1., 34.], PAINT)
        .cuboid([-11., -8., 33.], [10., 2., 35.], EDGE)
        .cuboid([-8., 1., 27.], [7., 2., 30.], INK)
        .cuboid([-8., 2., 30.], [7., 4., 31.], COPPER)
        .cylinder([9., 0., 23.], 2, 0.6, 18., COPPER)
        .cuboid([2., -0.5, 37.], [9., 0.5, 42.], PAINT);
    for (x, z) in [(-3., 17.), (1., 19.4)] {
        m = m
            .cuboid([x - 6., 1., z], [x + 6., 8., z + 2.4], MILK)
            .cuboid([x - 1., 1., z + 2.3], [x + 1., 8., z + 2.8], plain(RED))
            .cuboid([x - 6., 4., z + 2.4], [x + 6., 5., z + 2.8], plain(RED));
    }
    m
}

// The chalk is still on the ledge. Two neat rows of times, then a dash.
fn next_train(mut m: Model) -> Model {
    m = m
        .cuboid([-10., -5., 17.], [10., -1., 36.], OAK)
        .cuboid([-9., -1., 18.], [9., 0., 35.], INK)
        .cuboid([-10., 0., 18.], [10., 3., 19.], COPPER)
        .cuboid([-10., -5., 35.], [10., 3., 37.], IRONWORK)
        .cuboid([-8., 2., 34.], [8., 3., 35.], LIGHT);
    for (x, z, w) in [
        (-7., 31., 6.),
        (2., 31., 4.),
        (-7., 27., 4.),
        (2., 27., 6.),
        (-7., 23., 7.),
    ] {
        m = m.cuboid([x, 0., z - 1.], [x + w, 0.6, z + 0.6], SNOWCAP);
    }
    m.capsule([2., 2., 20.], [7., 1.5, 20.], 0.8, MILK).cuboid(
        [-6., 2., 17.],
        [-1., 5., 20.],
        plain(LEATHER),
    )
}

fn film(mut m: Model) -> Model {
    m = m
        .cuboid([-9., -6., 17.], [6., 5., 25.], INK)
        .cuboid([-7., 5., 19.], [-1., 5.6, 22.], PAINT)
        .cylinder([6., 0., 22.], 0, 2.4, 4., COPPER)
        .cylinder([9., 0., 22.], 0, 3.2, 2., INK)
        .cylinder([11., 0., 22.], 0, 2.6, 0.6, LIGHT);
    for x in [-6., 5.] {
        m = m
            .cylinder([x, -3., 30.], 1, 5.1, 5., plain(IRON))
            .cylinder([x, 2., 30.], 1, 5.3, 1., plain(BRASS))
            .cylinder([x, 3., 30.], 1, 1.2, 0.8, MILK);
        for i in 0..5 {
            let [a, b] = circle(i, 5);
            m = m.cylinder([x + a * 3.2, 3., 30. + b * 3.2], 1, 1.1, 0.5, INK);
        }
    }
    m
}

// The price is stitched to a scrap of red coat beside the cup.
fn buttons(mut m: Model) -> Model {
    m = m
        .cylinder([-3., -3., 17.], 2, 5.6, 11., plain(RED))
        .cylinder([-3., -3., 28.], 2, 6., 1.5, COPPER)
        .cylinder([-3., -3., 29.5], 2, 3., 1., MILK)
        .capsule([-1., 0., 22.], [4., 0., 27.], 1.7, COPPER)
        .capsule([-8., -3., 27.], [-8., 1., 34.], 0.75, INK)
        .capsule([-8., 1., 34.], [2., -4., 34.], 1., INK)
        .capsule([2., -4., 34.], [1., -3., 27.], 0.75, INK)
        .cylinder([6., 2., 17.], 2, 3., 5., MILK)
        .cylinder([6., 2., 22.], 2, 2., 0.4, plain(RUST))
        .cuboid([-8., 3., 17.], [2., 8., 18.], PAINT)
        .cylinder([-3., 5., 18.], 2, 3.2, 1.5, plain(BRASS));
    for x in [-4., -2.] {
        m = m.cylinder([x, 5., 19.5], 2, 0.58, 0.4, INK);
    }
    m
}

fn tooth(mut m: Model) -> Model {
    m = m
        .cylinder([-1., 0., 17.], 2, 7., 2., ENAMEL)
        .capsule([-2., 0., 21.], [-2., 0., 27.], 5.5, BONE)
        .capsule([-2., 0., 27.], [-1., 0., 33.], 4., MILK)
        .capsule([-1., 0., 33.], [3., 0., 38.], 2.65, MILK)
        .capsule([3., 0., 38.], [8., 0., 41.], 1.5, SNOWCAP);
    for (x, y, z) in [
        (-3., 5.3, 21.),
        (-3., 5.6, 25.),
        (-2., 4.7, 29.),
        (0., 3.8, 33.),
        (3., 2.7, 37.),
    ] {
        m = m.cuboid(
            [x - 2., y - 1.3, z],
            [x + 2., y + 0.6, z + 1.6],
            plain(IRON),
        );
    }
    m.cylinder([-1., 0., 19.], 2, 6.6, 1.5, FROST_LIGHT)
}

fn paint(mut m: Model) -> Model {
    // Fragments of rib used as runners, a blue stripe on each.
    for y in [-5., 0., 5.] {
        let z = 21. - y * 0.48;
        m = m
            .capsule([-8., y, z + 6.], [-5., y, z + 1.], 1.8, BONE)
            .capsule([-5., y, z + 1.], [8., y, z + 1.], 2., MILK)
            .capsule([1., y, z + 1.], [4., y, z + 1.], 2.2, plain(AZURE));
    }
    m.cylinder([5., -4., 18.], 2, 3., 12., IRONWORK)
        .cylinder([5., -4., 30.], 2, 3.3, 1., FROST_LIGHT)
        .capsule([5., -4., 31.], [8., -2., 36.], 0.75, OAK)
}

fn core_sample(mut m: Model) -> Model {
    m = m
        .cuboid([-10., -8., 16.], [10., -5., 33.], IRONWORK)
        .cuboid([-9., -5., 29.], [9., -4., 32.], FRAME);
    for (x, h) in [(-6., 11.), (0., 18.), (6., 9.)] {
        m = m
            .cylinder([x, 1., 17.], 2, 3., h, CRYSTAL)
            .cylinder([x, 1., 17.], 2, 3.15, 3., COPPER)
            .cylinder([x, 1., 15. + h], 2, 3.15, 2., EDGE)
            .cylinder(
                [x, 1., 17. + h],
                2,
                2.3,
                0.7,
                if h > 16. { HOT } else { FROST_LIGHT },
            );
    }
    m.cylinder([0., 1., 25.], 2, 3.1, 4., HOT)
}

// A small orrery. A warm wooden planet rides on the arm nearest the eye.
fn bead(mut m: Model) -> Model {
    m = m
        .cylinder([0., 0., 17.], 2, 5.6, 2., IRONWORK)
        .cylinder([0., 0., 19.], 2, 1.3, 11., COPPER)
        .ellipsoid([0., 0., 29.], [4.4, 4.4, 4.4], UV);
    for i in 0..20 {
        let orbit = |i| {
            let [x, y] = circle(i, 20);
            [x * 10., y * 8., 29. - x * 5.]
        };
        m = m.capsule(orbit(i), orbit(i + 1), 0.66, COPPER);
    }
    m.ellipsoid([7., 5.6, 25.5], [3.3, 3.3, 3.3], OAK)
        .ellipsoid([7., 5., 27.5], [1.5, 1.5, 1.5], plain(BRASS))
        .ellipsoid([-9., -3., 34.], [2.5, 2.5, 2.5], FROST_LIGHT)
}

fn radio(mut m: Model) -> Model {
    m = m
        .cuboid([-9., -6., 17.], [9., 5., 29.], ENAMEL)
        .cuboid([-8., 5., 22.], [0., 5.8, 28.], INK)
        .cuboid([1., 5., 25.], [8., 5.9, 27.], UV)
        .cylinder([5., 5., 21.], 1, 2.1, 2., COPPER)
        .cuboid([-7., -4., 29.], [7., 1., 31.], IRONWORK)
        .capsule([4., 0., 30.], [10., -3., 43.], 0.7, EDGE)
        .capsule([-4., 0., 30.], [-10., 2., 40.], 0.7, EDGE);
    for y in [22., 24., 26., 28.] {
        m = m.cuboid([-8., 5.8, y], [0., 6.5, y + 0.65], EDGE);
    }
    m.capsule([-8., 3., 17.], [-6., 6., 20.], 1.2, INK)
}

// Paper stars pasted to the glass above an empty bed.
fn paper_stars(mut m: Model) -> Model {
    m = m
        .cuboid([-9., -6., 16.], [9., 6., 19.], plain(LINEN))
        .ellipsoid([-6., 0., 19.5], [3.8, 5.6, 1.8], MILK)
        .cuboid([-1., -7., 18.], [9., 7., 21.], ENAMEL)
        .cuboid([-2., -7., 21.], [1., 7., 22.], MILK)
        .cuboid([-9., -7., 18.], [9., -5., 35.], plain(GLASS))
        .cuboid([-10., -7., 35.], [10., -3., 37.], EDGE)
        .cuboid([-10., -7., 17.], [-9., -3., 35.], ENAMEL)
        .cuboid([9., -7., 17.], [10., -3., 35.], ENAMEL);
    for (x, y, z, shine) in [
        (-6., -4.5, 26., LIGHT),
        (0., -4.5, 31., UV),
        (6., -4.5, 25., FROST_LIGHT),
    ] {
        m = m
            .capsule([x - 3., y, z], [x + 3., y, z], 0.85, shine)
            .capsule([x, y, z - 3.5], [x, y, z + 3.5], 0.9, shine)
            .ellipsoid([x, y, z], [1.85, 1.05, 1.85], shine);
    }
    m
}

#[test]
fn every_stamp_has_a_different_shelf_and_a_drawer_that_opens() {
    let mut pictures = std::collections::HashSet::new();
    for stamp in crate::expedition::album::STAMPS {
        for open in [false, true] {
            let (picture, _) = case(stamp.stop, open).draw();
            assert!(
                pictures.insert(picture.data.unwrap()),
                "{:?}, open={open}",
                stamp.stop
            );
        }
    }
}
