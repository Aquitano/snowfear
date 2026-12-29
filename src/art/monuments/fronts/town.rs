use super::*;

/// A concrete parking ramp with chevrons, a neon P and a chalked
/// departure board wedged above the window.
pub(super) fn ramp() -> Model {
    let concrete = textured(STONE, Texture::Plates(16., 13.)).grimy(0.9);
    let mut m = Model::new()
        .cuboid([-38., -9., 55.], [36., 13., 67.], concrete)
        .cuboid([-30., -7., 67.], [31., 7., 93.], SLATE)
        .cuboid([-11., 8., 50.], [11., 14., 55.], BLUE)
        .cuboid([-33., -9., 64.], [-11., 9., 127.], DARK)
        .cuboid([-31., 9., 91.], [-13., 11., 125.], SLATE)
        .cuboid([-35., -10., 127.], [-9., 13., 132.], SNOWCAP);
    m = panes(m, [9., 9., 71.], 4, 13., COLD);
    m = typeface(m, "P", [-22., 11., 98.], 4., BLUE);
    m = eave(m, [11., 14., 92.], 22., 25., EDGE);
    m = m.cuboid([-4., -4., 98.], [27., 7., 114.], DARK);
    m = typeface(m, "0512", [11.5, 7., 101.], 1.85, plain(PAPER));
    for x in [-22., -10., 2., 14.] {
        m = m
            .capsule([x, 14., 58.], [x + 5., 14., 61.], 1., BLUE)
            .capsule([x + 5., 14., 61.], [x, 14., 65.], 1., BLUE);
    }
    m
}

/// Street entrance to the cinema. The ticket seller had a room above
/// the canopy and the two poster cases still hold different programmes.
pub(super) fn cinema() -> Model {
    let mut m = Model::new()
        .cuboid([-51., -9., 47.], [48., 8., 105.], SLATE)
        .cuboid([-52., -11., 49.], [51., 22., 60.], PAINT)
        .cuboid([-53., -11., 59.], [52., 24., 62.], COPPER)
        .cuboid([-50., -11., 62.], [49., 22., 65.], SNOWCAP)
        .cuboid([-42., 21., 51.], [41., 23., 57.], LIGHT);
    for x in [-25., 3., 31.] {
        m = panes(
            m,
            [x, 10., 73.],
            3,
            23.,
            if x == 3. { LIGHT } else { plain(GLASS) },
        );
    }
    for i in 0..15 {
        let x = -49. + 7. * i as f32;
        m = m.cuboid([x, 23., 58.], [x + 3., 25., 61.], NEON);
    }
    for (x, paint, back) in [(-27., PAINT, plain(PAPER)), (23., PALE_METAL, SLATE)] {
        m = m
            .cuboid([x - 9., -4., 0.], [x + 9., 6., 50.], IRONWORK)
            .cuboid([x - 8., 6., 9.], [x + 8., 7., 39.], COPPER)
            .cuboid([x - 7., 7., 10.], [x + 7., 8., 38.], back)
            .cylinder([x, 8., 29.], 1, 4.4, 1.5, paint)
            .cuboid([x - 5., 8., 14.], [x + 5., 9., 16.], paint)
            .capsule([x - 5., 9., 18.], [x + 6., 9., 25.], 1.3, paint);
    }
    m = eave(m, [0., 14., 103.], 52., 28., PALE_METAL);
    m = m
        .cuboid([-40., -2., 104.], [40., 10., 133.], DARK)
        .cuboid([-36., 10., 108.], [36., 11., 110.], COPPER)
        .cuboid([-36., 10., 128.], [36., 11., 130.], COPPER);
    m = typeface(m, "CINEMA", [0., 11., 112.], 2.65, NEON);
    for (n, x) in [(-1., -46.), (1., 46.)] {
        for j in 0..3 {
            let at = x - n * 4. * j as f32;
            m = m.cuboid(
                [at - 1., 9., 66.],
                [at + 1., 12., 119. - j as f32 * 6.],
                NEON,
            );
        }
    }
    m
}

/// The lowest balcony in the tower block. A row of cups is still out
/// under the striped awning and a brass coat button pays for a drink.
pub(super) fn cafe() -> Model {
    let mut m = Model::new()
        .cuboid([-38., -11., 51.], [38., 10., 91.], OAK)
        .cuboid([-40., -13., 48.], [40., 14., 53.], SLATE)
        .cuboid([-14., 11., 46.], [14., 15., 49.], LIGHT)
        .cuboid([-32., 9., 55.], [32., 18., 59.], COPPER);
    m = panes(m, [0., 11., 63.], 7, 19., LIGHT);
    for i in -5..6 {
        let x = i as f32 * 7.;
        let cloth = if i % 2 == 0 { PAINT } else { PALE_METAL };
        for j in 0..5 {
            let y = j as f32 * 4.;
            let z = 89. - j as f32 * 2.;
            m = m.cuboid([x - 3.5, y + 5., z], [x + 3.5, y + 10., z + 3.], cloth);
        }
        m = m.cuboid([x - 3.5, 25., 76.], [x + 3.5, 26., 82.], cloth);
    }
    for x in [-20., -11., -2., 7.] {
        m = m
            .cylinder([x, 14., 59.], 2, 2.4, 5., plain(PAPER))
            .cylinder([x, 14., 64.], 2, 1.8, 0.6, DARK)
            .cylinder([x + 2.6, 14., 62.], 1, 1.45, 1.3, plain(PAPER));
    }
    m = m.cylinder([24., 12., 66.], 1, 8.5, 3., COPPER);
    for x in [22., 26.] {
        for z in [64., 68.] {
            m = m.cylinder([x, 15., z], 1, 1.2, 0.6, DARK);
        }
    }
    m = eave(m, [0., 13., 89.], 42., 26., SLATE);
    m = m.cuboid([-24., -3., 96.], [24., 5., 114.], SLATE);
    typeface(m, "CAFE", [0., 5., 98.], 2.65, LIGHT)
}
