use super::*;

/// A porch with carved bargeboards, a warm loft and two different skis.
pub(super) fn porch() -> Model {
    let mut m = Model::new();
    for x in [-17., 17.] {
        m = m
            .cuboid([x - 3., -5., 0.], [x + 3., 6., 58.], OAK)
            .cuboid([x - 4., -6., 0.], [x + 4., 7., 9.], SANDSTONE)
            .cuboid([x - 4., -5., 39.], [x + 4., 7., 42.], PAINT)
            .capsule([x, 4., 32.], [x * 0.3, 4., 51.], 1.6, TAR);
    }
    m = m
        .cuboid([-34., -17., 51.], [34., 11., 76.], OAK)
        .cuboid([-38., -17., 49.], [38., 14., 55.], TAR)
        .cuboid([-6., 10., 46.], [6., 14., 51.], LIGHT);
    // Each course steps in towards the ridge. White edging and a dark
    // exposed band keep the pitch legible under snow.
    for i in 0..10 {
        let w = 34. - i as f32 * 3.4;
        let z = 74. + 2.8 * i as f32;
        m = m.cuboid([-w, -17., z], [w, 11., z + 3.], OAK);
        for side in [-1., 1.] {
            let at = (w - 2.) * side;
            m = m
                .cuboid([at - 5., -20., z], [at + 5., 19., z + 4.], TAR)
                .cuboid([at - 5., -20., z + 4.], [at + 5., 19., z + 9.], SNOWCAP);
        }
    }
    m = panes(m, [0., 12., 60.], 4, 17., LIGHT);
    for side in [-1., 1.] {
        m = m
            .capsule([0., 19., 104.], [side * 37., 19., 73.], 2., PAINT)
            .cuboid(
                [side * 27. - 3., 11., 62.],
                [side * 27. + 3., 14., 73.],
                PAINT,
            );
    }
    for (x, dx, wood) in [(23., -6., FRAME), (30., -9., PAINT)] {
        m = m
            .capsule([x, 7., 0.], [x + dx, 4., 44.], 1.6, wood)
            .capsule([x + dx, 4., 44.], [x + dx, 7., 49.], 1.35, wood);
    }
    m.cuboid([-25., -10., 71.], [-17., 0., 113.], IRONWORK)
        .cuboid([-27., -12., 112.], [-15., 2., 115.], EDGE)
}

/// The seed tins are still sorted by the colour of the label. Vines have
/// wound their way out through a missing pane on the left.
pub(super) fn arbour() -> Model {
    let mut m = Model::new();
    for x in [-19., 19.] {
        m = m
            .cylinder([x, 0., 0.], 2, 2.4, 71., COPPER)
            .cylinder([x, 0., 0.], 2, 5., 9., EDGE)
            .capsule([x, 0., 43.], [x * 0.5, 0., 54.], 1.4, COPPER);
    }
    for y in [0., 17.] {
        m = m
            .cuboid([-38., y - 1.6, 51.], [38., y + 1.6, 55.], SLATE)
            .capsule([-38., y, 53.], [0., y, 82.], 1.7, COPPER)
            .capsule([0., y, 82.], [38., y, 53.], 1.7, COPPER);
    }
    for i in -4..=4 {
        let x = i as f32 * 8.;
        let z = 82. - x.abs() * 0.76;
        m = m.cylinder([x, -6., z], 1, 1.3, 25., SLATE);
        if i != -2 {
            m = m.cuboid(
                [x - 4., -5., z - 2.],
                [x + 4., 18., z],
                textured(GLASS, Texture::Pane(5)),
            );
        }
        let tin = match (i + 4) % 3 {
            0 => PAINT,
            1 => WATER_GREEN,
            _ => FRAME,
        };
        m = m.cylinder([x, 13., 55.], 2, 2.85, 8., tin).cylinder(
            [x, 13., 59.],
            2,
            3.,
            2.,
            plain(PAPER),
        );
    }
    for i in 0..16 {
        let a = i as f32 * 2.41;
        let z = 39. + 2. * i as f32;
        m = m.ellipsoid(
            [-20. + 6. * a.cos(), 16. + a.sin() * 3., z],
            [4., 3., 2.],
            plain(GREEN),
        );
    }
    m.cuboid([-9., 11., 48.], [9., 17., 52.], PALM)
}

const WATER_GREEN: Material = textured(TEAL, Texture::Flaking(IRON));

/// A timber grading shed. The full size wheel is downstream, this rack
/// holds staves and the oak spokes cut for it.
pub(super) fn sawloft() -> Model {
    let mut m = Model::new()
        .cuboid([-40., -8., 47.], [40., 17., 52.], TAR)
        .cuboid([-33., -8., 52.], [33., 10., 86.], OAK)
        .cuboid([-12., 15., 49.], [6., 22., 53.], LIGHT);
    m = panes(m, [-14., 11., 60.], 3, 17., LIGHT);
    for x in [-34., 0., 34.] {
        m = m
            .cuboid([x - 3., -4., 29.], [x + 3., 14., 89.], TAR)
            .capsule([x, 3., 32.], [x, 18., 49.], 2.2, OAK);
    }
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        m = m.capsule(
            [17., 12., 68.],
            [17. + a.cos() * 15., 12., 68. + a.sin() * 15.],
            1.6,
            FRAME,
        );
        for s in 0..2 {
            let b = a + s as f32 * TAU / 16.;
            let c = b + TAU / 16.;
            m = m.capsule(
                [17. + b.cos() * 15., 12., 68. + b.sin() * 15.],
                [17. + c.cos() * 15., 12., 68. + c.sin() * 15.],
                1.7,
                TAR,
            );
        }
    }
    for i in 0..5 {
        let half = 44. - i as f32 * 6.;
        let z = 86. + i as f32 * 4.;
        m = m.cuboid(
            [-half, -14., z],
            [half, 20., z + 4.],
            if i == 0 { SLATE } else { SNOWCAP },
        );
    }
    m.cylinder([17., 11., 68.], 1, 4., 6., COPPER)
}

/// The ticket office extends over the open hatch. A pair of punched
/// tickets is caught under the slider beside the port lamp.
pub(super) fn tickets() -> Model {
    let mut m = Model::new()
        .cuboid([-46., -12., 56.], [46., 12., 91.], SLATE)
        .cuboid([-51., -13., 53.], [51., 14., 59.], PALE_METAL)
        .cuboid([-11., 8., 50.], [11., 13., 54.], BLUE);
    for x in [-27., 27.] {
        m = m
            .cuboid([x - 3., -4., 0.], [x + 3., 4., 55.], IRONWORK)
            .cuboid([x - 4., -4., 37.], [x + 4., 6., 43.], PAINT)
            .capsule([x, 1., 35.], [x * 0.5, 1., 54.], 2., EDGE);
    }
    m = panes(m, [0., 13., 64.], 7, 19., COLD);
    for (x, colour) in [(-38., HOT), (38., PALM)] {
        m = m
            .cuboid([x - 4., 12., 71.], [x + 4., 16., 78.], colour)
            .cuboid([x - 6., 12., 78.], [x + 6., 17., 81.], EDGE);
    }
    for x in [-21., -15.] {
        m = m
            .cuboid([x - 2., 15., 56.], [x + 2., 16., 63.], plain(PAPER))
            .cuboid([x - 1., 16., 60.], [x + 1., 17., 61.], DARK);
    }
    m = eave(m, [0., 17., 89.], 50., 32., PALE_METAL);
    m.cylinder([29., -6., 96.], 2, 1.2, 29., EDGE)
        .cuboid([10., -7., 113.], [29., -5., 122.], PAINT)
}
