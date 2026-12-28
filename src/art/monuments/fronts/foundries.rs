use super::*;

const BRICKS: Material = textured(BRICK, Texture::Bricks).grimy(0.7);
const WATER: Material = textured(TEAL, Texture::Flaking(IRON)).rusty(0.25);

/// A brick drying loft with cast-iron windows, a high gable and a spare
/// pair of red boots put beside the warmest pipe.
pub(super) fn drying_room() -> Model {
    let mut m = Model::new()
        .cuboid([-76., -10., 58.], [76., 8., 96.], BRICKS)
        .cuboid([-77., -11., 57.], [77., 10., 61.], EDGE);
    for x in [-57., -19., 19., 57.] {
        let glass = if x == 57. { plain(GLASS) } else { LIGHT };
        m = panes(m, [x, 9., 68.], 4, 21., glass);
    }
    for x in [-74., -38., 0., 38., 74.] {
        m = m
            .cuboid([x - 3., -4., 32.], [x + 3., 12., 101.], BRICKS)
            .cuboid([x - 4., -4., 97.], [x + 4., 13., 101.], SANDSTONE);
    }
    m = eave(m, [0., 13., 95.], 79., 28., EDGE);
    // The factory number rises above the roofline.
    m = m
        .cuboid([-27., -9., 96.], [27., 8., 120.], BRICKS)
        .cuboid([-21., -9., 120.], [21., 8., 128.], BRICKS)
        .cuboid([-17., 8., 99.], [17., 10., 124.], DARK)
        .cuboid([-23., -10., 128.], [23., 11., 132.], SNOWCAP);
    m = typeface(m, "14", [0., 10., 102.], 3.7, plain(PAPER));
    for (x, top) in [(-57., 145.), (-43., 124.)] {
        m = m
            .cylinder([x, -7., 91.], 2, 5., top - 91., PAINT)
            .cylinder([x, -7., top - 3.], 2, 6., 3., EDGE)
            .cylinder([x, -7., top - 6.], 2, 5.25, 2., PALE_METAL)
            .cylinder([x, -7., 102.], 2, 5.5, 4., EDGE);
    }
    m = m.cylinder([-66., 12., 61.], 0, 2.4, 92., COPPER).cuboid(
        [-27., 11., 61.],
        [-9., 16., 65.],
        HOT,
    );
    for x in [-27., -18.] {
        m = m
            .cuboid([x - 2., 11., 65.], [x + 2., 15., 74.], PAINT)
            .cuboid([x - 3., 12., 65.], [x + 2., 19., 69.], PAINT)
            .cuboid([x - 3., 11., 65.], [x + 2., 19., 66.], DARK);
    }
    m
}

/// Insulated water mains from the cold room to the municipal baths.
pub(super) fn pipes() -> Model {
    let wrap = textured(LAGGING, Texture::Wound(5.));
    let mut m = Model::new()
        .cuboid([-11., -7., 51.], [48., 8., 93.], IRONWORK)
        .cuboid([-9., 8., 50.], [46., 12., 56.], EDGE)
        .cuboid([8., 11., 50.], [24., 13., 54.], BLUE);
    for (i, x) in [0., 18., 36.].into_iter().enumerate() {
        let top = [126., 108., 136.][i];
        let coat = if i == 1 { WATER } else { wrap };
        m = m
            .cylinder([x, 0., 65.], 2, 6., top - 65., coat)
            .capsule([x, 0., top], [x, -35., top], 5.9, coat)
            .capsule([x, -35., top], [x, -35., 68.], 5.8, coat);
        for z in [94., top - 3.] {
            m = m.cylinder([x, 0., z], 2, 7.3, 2.2, COPPER);
        }
        m = m.cylinder([x, -18., top], 1, 6.8, 3., EDGE);
    }
    m = m.cuboid([-8., 8., 63.], [45., 11., 88.], WATER);
    m = typeface(m, "H2O", [18., 11., 67.], 3., COLD);
    eave(m, [18., 15., 88.], 31., 18., PALE_METAL)
}

/// Moving steel was once shaped here. Three heavy dies still hang in
/// the frame, each at a different height.
pub(super) fn press() -> Model {
    let mut m = Model::new()
        .cuboid([-64., -9., 61.], [64., 11., 69.], IRONWORK)
        .cuboid([-64., -9., 113.], [64., 11., 122.], FRAME)
        .cuboid([-42., -9., 69.], [42., -6., 113.], DARK)
        .cuboid([-46., 8., 70.], [46., 12., 74.], HOT);
    for x in [-57., 57.] {
        m = m
            .cuboid([x - 5., -6., 32.], [x + 5., 8., 133.], IRONWORK)
            .cuboid([x - 7., -8., 110.], [x + 7., 10., 124.], PAINT)
            .cuboid([x - 4., 8., 69.], [x + 4., 10., 106.], FRAME);
    }
    for (x, z) in [(-26., 79.), (0., 92.), (26., 83.)] {
        m = m
            .cylinder([x, 0., z], 2, 4.4, 135. - z, PALE_METAL)
            .cylinder([x, 0., 125.], 2, 7., 12., PAINT)
            .cuboid([x - 10., -7., z], [x + 10., 8., z + 8.], EDGE)
            .cuboid([x - 11., -9., z - 2.], [x + 11., 10., z + 1.], PALE_METAL);
    }
    for x in [-40., -23., -6., 11., 28.] {
        m = m.capsule([x, 12., 114.], [x + 6., 12., 121.], 2., DARK);
    }
    eave(m, [0., 17., 122.], 66., 31., EDGE)
}

/// The lever frame and a green signal on a wire rope.
pub(super) fn interlock() -> Model {
    let mut m = Model::new();
    for x in [-24., 24.] {
        m = m
            .cuboid([x - 3., -3., 0.], [x + 3., 4., 61.], IRONWORK)
            .capsule([x, 0., 27.], [x * 0.42, 0., 53.], 1.9, EDGE)
            .cuboid([x - 4., -5., 17.], [x + 4., 6., 22.], PALE_METAL);
    }
    m = m
        .cuboid([-54., -14., 52.], [54., 11., 74.], SLATE)
        .cuboid([-55., -15., 50.], [55., 15., 54.], EDGE)
        .cuboid([-47., -10., 74.], [47., 9., 92.], SLATE)
        .cuboid([-11., 8., 43.], [-5., 14., 50.], PALM);
    for x in [-30., 0., 30.] {
        m = panes(m, [x, 10., 75.], 3, 15., LIGHT);
    }
    m = eave(m, [0., 15., 92.], 52., 31., SLATE);
    for i in 0..9 {
        let x = -37. + i as f32 * 9.;
        let end = if [2, 3, 7].contains(&i) { 28. } else { 17. };
        m = m
            .capsule([x, 15., 57.], [x, end, 72.], 0.95, EDGE)
            .cylinder(
                [x, end, 70.],
                2,
                1.8,
                5.,
                if i % 3 == 0 { PAINT } else { COPPER },
            );
    }
    m.cuboid([30., 0., 94.], [33., 4., 126.], EDGE)
        .cuboid([26., 0., 107.], [37., 7., 124.], DARK)
        .cylinder([31., 6., 118.], 1, 3.8, 2., PALM)
        .cylinder([31., 6., 111.], 1, 3., 2., PAINT)
}

/// The rails run through open space between the two heavy timber posts.
pub(super) fn pit_head() -> Model {
    let mut m = Model::new();
    for x in [-32., 32.] {
        m = m
            .cuboid([x - 4., -5., 0.], [x + 4., 6., 67.], OAK)
            .cuboid([x - 5., -6., 0.], [x + 5., 7., 12.], EDGE)
            .cuboid([x - 5., -6., 46.], [x + 5., 7., 50.], FRAME)
            .capsule([x, 3., 28.], [x * 0.43, 3., 58.], 3., TAR);
    }
    m = m
        .cuboid([-44., -10., 57.], [44., 8., 78.], TAR)
        .cuboid([-14., 8., 52.], [14., 11., 56.], LIGHT)
        .cuboid([-35., 8., 59.], [35., 10., 76.], FRAME);
    m = typeface(m, "PIT 4", [0., 10., 61.], 2.65, DARK);
    m = eave(m, [0., 14., 78.], 45., 28., EDGE);
    for x in [-30., 30.] {
        m = m
            .cuboid([x - 4., -5., 83.], [x + 4., 4., 100.], EDGE)
            .cuboid([x - 3., 4., 91.], [x + 3., 5., 98.], HOT);
    }
    m
}
