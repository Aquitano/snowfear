use super::*;

/// A tusk exposed at the ice edge. The row of iron staples leads to
/// a survey flag frozen hard in the wind.
pub(super) fn steps() -> Model {
    let mut m = Model::new();
    let point = |t: f32| [26. * t * t, -13. * t, 24. + 91. * t - 20. * t * t];
    for i in 0..13 {
        let t = i as f32 / 13.;
        let [x, y, z] = point(t);
        let width = 12. - 10. * t;
        m = m.capsule([x, y, z], point(t + 1. / 13.), width, BONE);
        if i % 2 == 0 {
            m = m
                .cuboid(
                    [x - 6., y + width - 2., z],
                    [x + 5., y + width + 4., z + 2.],
                    EDGE,
                )
                .cuboid(
                    [x - 5., y + width - 1., z + 2.],
                    [x + 4., y + width + 3., z + 3.],
                    CRYSTAL,
                );
        }
    }
    m = m
        .cylinder([21., -12., 88.], 2, 1.15, 32., EDGE)
        .cuboid([0., -13., 107.], [21., -11., 118.], PAINT)
        .cuboid([13., -14., 107.], [16., -11., 118.], PALE_METAL)
        .capsule([-7., 0., 56.], [-9., 13., 56.], 1.2, EDGE)
        .cuboid([-13., 9., 51.], [-5., 16., 57.], BLUE);
    for stretch in 0..6 {
        let t = stretch as f32 / 6.;
        let cable = |at: f32| {
            let [x, y, z] = point(at);
            [x - 10. + 6. * at, y + 11. - 8. * at, z + 9.]
        };
        m = m.capsule(cable(t), cable(t + 1. / 6.), 0.86, PAINT);
    }
    m
}

/// The carcass was a windbreak. The last crew used the blue ends of
/// its ribs to support a narrow deck over the freight container.
pub(super) fn sledge() -> Model {
    let blue_paint = textured(DENIM, Texture::Flaking(PAPER));
    let mut m = Model::new()
        .cuboid([-31., -13., 41.], [31., 15., 46.], OAK)
        .cuboid([-27., -8., 46.], [27., 10., 64.], TAR)
        .cuboid([-23., 13., 41.], [-15., 17., 46.], HOT);
    m = panes(m, [0., 11., 50.], 5, 10., LIGHT);
    for (i, x) in [-27., -14., 0., 14., 27.].into_iter().enumerate() {
        let top = [68., 75., 81., 78., 69.][i];
        m = m
            .capsule([x, -8., 45.], [x, -6., top], 2.7, BONE)
            .capsule([x, -6., top], [x, 1., top + 9.], 2.5, BONE)
            .capsule([x, 1., top + 9.], [x - 3., 13., top + 10.], 2., blue_paint)
            .capsule(
                [x - 3., 13., top + 10.],
                [x - 5., 20., top + 6.],
                1.45,
                blue_paint,
            );
    }
    m = m
        .cylinder([-25., 7., 68.], 0, 4.4, 49., PAINT)
        .cylinder([-24., 7., 68.], 0, 4.7, 3., EDGE)
        .cylinder([16., 7., 68.], 0, 4.7, 3., EDGE);
    m
}

/// Shelves of ice samples behind a night watchman's window. One core
/// has melted in its tube and glows amber above the door.
pub(super) fn samples() -> Model {
    let mut m = Model::new()
        .cuboid([-38., -10., 51.], [38., 10., 93.], IRONWORK)
        .cuboid([-41., -10., 52.], [41., 15., 57.], SLATE)
        .cuboid([-10., 12., 47.], [10., 16., 51.], COLD);
    for side in [-1., 1.] {
        let x = 20. * side;
        m = m
            .cuboid([x - 3., -4., 0.], [x + 3., 5., 54.], EDGE)
            .capsule([x, 0., 30.], [x * 0.49, 0., 53.], 1.65, SLATE);
    }
    for i in -3i32..=3 {
        let x = i as f32 * 9.;
        let tube = if i == 1 {
            HOT
        } else if i % 2 == 0 {
            CRYSTAL
        } else {
            BLUE
        };
        m = m.cylinder([x, 11., 60.], 2, 3.2, 26., tube);
        for z in [59., 79., 86.] {
            m = m.cylinder([x, 11., z], 2, 3.8, 2., PALE_METAL);
        }
    }
    m = eave(m, [0., 19., 91.], 41., 31., SLATE);
    // Probe and horizontal braces in silhouette above the snow cap.
    m.cylinder([-28., -5., 96.], 2, 1.25, 44., EDGE)
        .cylinder([-28., -5., 138.], 2, 2.1, 4., HOT)
        .capsule([-12., -5., 98.], [-28., -5., 130.], 0.7, EDGE)
}
