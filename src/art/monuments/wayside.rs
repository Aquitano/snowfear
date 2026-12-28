//! A view through the windows as the train crosses into a new land.
//! The fixed structures and their moving parts are shared by both cameras.

use super::*;

const COAL: Material = plain(DARK_WOOD).grimy(0.7);
const PALE_RAIL: Material = plain(PALE).snowed(0.8);
const NEON: Material = textured(FLARE, Texture::Glowing);
const FROST: Material = textured(AZURE, Texture::Glowing);
const ARC: Material = textured(VIOLET, Texture::Glowing);
const RUSTED: Material = textured(RUST, Texture::Plates(17., 11.)).rusty(0.67);
const GRAVEL: Material = textured(SOOT, Texture::Eaten(IRON, 0.41)).snowed(0.4);

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    use Land::*;
    for (land, landmark) in [
        (Works, spillway()),
        (Woods, lookout()),
        (Waste, windmill()),
        (City, diner()),
        (Ice, submarine()),
        (Institute, conductor()),
    ] {
        models.push((Look::Wayside(land), landmark));
        for n in 0..if land == Ice { 1 } else { 8 } {
            let picture = match land {
                Works => pour(n),
                Woods => caribou(n),
                Waste => blades(n),
                City => neon_fox(n),
                Ice => scope(),
                Institute => discharge(n),
            };
            models.push((Look::Alongside(land, n), picture));
        }
    }
}

// An open runner feeds a pig bed from the foot of the blast
// furnace. A few dark pigs have already cooled at the bottom of the run.
fn spillway() -> Model {
    let brick = textured(BRICK, Texture::Bricks).grimy(0.74);
    let mut m = Model::new()
        .cuboid([-44., -59., 0.], [29., 60., 9.], GRAVEL)
        .cuboid([-39., -52., 7.], [7., 50., 61.], brick)
        .cuboid([-44., -58., 59.], [12., 54., 65.], EDGE)
        .cuboid([-31., -46., 62.], [2., 49., 76.], RUSTED)
        .cuboid([6., -10., 33.], [13., 10., 46.], COAL)
        .cuboid([12., -8., 35.], [15., 8., 42.], HOT)
        .cuboid([13., -11., 33.], [33., 11., 36.], IRONWORK)
        .cuboid([14., -7., 36.], [34., 7., 37.], LIGHT)
        .cuboid([21., -44., 7.], [48., 43., 13.], IRONWORK)
        .cuboid([25., -35., 13.], [44., 36., 14.], HOT);
    for side in [-1., 1.] {
        let y = side * 33.;
        m = m
            .cylinder([-15., y, 75.], 2, 14., 53., brick)
            .cylinder([-15., y, 113.], 2, 14.4, 6., PALE_RAIL)
            .cylinder([-15., y, 126.], 2, 15., 6., IRONWORK)
            .cylinder([-15., y, 131.], 2, 12., 1.4, COAL)
            .cylinder([11., y, 9.], 2, 7., 65., RUSTED)
            .capsule([11., y, 71.], [-6., y, 92.], 6., RUSTED)
            .cuboid(
                [12., side * 8. - 1.5, 35.],
                [33., side * 8. + 1.5, 40.],
                GRAVEL,
            )
            .cuboid([-38., y - 7., 10.], [17., y + 7., 26.], FRAME);
        for z in [32., 53., 67.] {
            m = m.cylinder([11., y, z], 2, 8., 3., PALE_RAIL);
        }
    }
    for i in -5..=5 {
        let y = i as f32 * 7.;
        m = m.cuboid([25., y - 1., 14.], [45., y + 1., 16.], IRONWORK);
        if !(-3..=2).contains(&i) {
            m = m.cuboid([25., y + 1., 14.], [44., y + 6., 17.], RUSTED);
        }
    }
    // A warning cage over the soot-black hatch.
    for y in [-22., -18., -14., 14., 18., 22.] {
        m = m.cuboid([7., y, 45.], [9., y + 3., 55.], HOT);
    }
    m
}

// The lip and trough stay fixed. A thin stream falls between them, with a
// separate spray at the bottom so the sparks can arc over the lip.
fn pour(n: u8) -> Model {
    let mut m = Model::new();
    for i in 0..6 {
        let t = i as f32;
        let y = ((t + n as f32) * 2.1).sin();
        m = m.cuboid(
            [0.6 * t - 1., -5. + y, 18. - 4. * t],
            [0.65 * t + 3., 4. + y, 23. - 4. * t],
            if (n + i).is_multiple_of(3) {
                HOT
            } else {
                LIGHT
            },
        );
    }
    for i in 0..10 {
        let u = ((n + 3 * i) % 8) as f32 / 8.;
        let [x, y] = circle(i as usize, 10);
        let at = Vec3::new(
            4. + x * 14. * u,
            y * 21. * u,
            (32. + (i % 4) as f32 * 6.) * u * (1. - u),
        );
        m = m.capsule(
            at.to_array(),
            (at + Vec3::new(x, y, 1. - u * 2.) * 1.6).to_array(),
            0.85,
            if i % 2 == 0 { LIGHT } else { HOT },
        );
    }
    m
}

// Fire warden's post. The birch ladder is lashed to a corner post. A single
// round woodpile under the floor and a washing line tell you somebody stayed.
fn lookout() -> Model {
    let wood = textured(WOOD, Texture::Planks(2, 6.)).grimy(0.28);
    let dark = textured(DARK_WOOD, Texture::Planks(0, 5.)).snowed(0.33);
    let mut m = Model::new()
        .cuboid([-32., -30., 57.], [32., 30., 63.], dark)
        .cuboid([-22., -23., 63.], [22., 23., 80.], wood)
        .cuboid([-21., -22., 80.], [21., 22., 95.], LIGHT)
        .cuboid([-25., -26., 95.], [25., 26., 100.], dark)
        .cuboid([-28., -29., 100.], [28., 29., 104.], PALE_RAIL)
        .cuboid([-19., -18., 104.], [19., 18., 109.], SLATE)
        .cylinder([-13., -11., 107.], 2, 5., 24., RUSTED)
        .cylinder([-13., -11., 129.], 2, 6., 4., COAL)
        .cylinder([-13., -11., 132.], 2, 4., 1.5, COAL);
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            m = m
                .cylinder([a * 21., b * 22., 0.], 2, 4., 95., wood)
                .capsule([a * 21., b * 22., 7.], [-a * 21., b * 22., 56.], 2., dark)
                .capsule([a * 21., b * 22., 4.], [a * 21., -b * 22., 54.], 2., dark);
        }
        let x = 30. + a * 1.;
        m = m
            .cylinder([x, a * 6., 1.], 2, 1.5, 70., BONE)
            .cuboid([21., a * 9. - 1., 78.], [23., a * 9. + 1., 96.], dark)
            .cuboid([a * 9. - 1., 22., 78.], [a * 9. + 1., 24., 96.], dark)
            .cuboid([-25., a * 28. - 1., 69.], [27., a * 28. + 1., 71.], wood);
    }
    for i in 0..10 {
        m = m.cylinder([30., -6., i as f32 * 6. + 6.], 1, 1., 12., BONE);
    }
    for n in 0..5 {
        for i in 0..5 - n {
            let at = [
                -12.,
                (i as f32 - 2.) * 7. + 3.5 * n as f32,
                3.8 + 6. * n as f32,
            ];
            m = m
                .cylinder(at, 0, 3.8, 28., wood)
                .cylinder([16., at[1], at[2]], 0, 2.9, 0.5, BONE);
        }
    }
    let post = [14., 64., 37.];
    m = m
        .cylinder([14., 64., 0.], 2, 2., 39., dark)
        .capsule([21., 22., 42.], post, 0.7, dark);
    for i in 0..3 {
        let y = 28. + i as f32 * 11.;
        m = m.cuboid(
            [17. - i as f32 * 1.5, y, 25. + i as f32 * 2.],
            [20. - i as f32 * 1.5, y + 7., 41. - i as f32 * 1.3],
            [PAINT, BONE, SLATE][i],
        );
    }
    m
}

// The runners gallop toward the head of the train. Stagger the pairs of
// hooves, fold the knees on the recovery and keep the white rump visible.
fn caribou(n: u8) -> Model {
    let hide = textured(RUST, Texture::Eaten(DARK_WOOD, 0.13)).grimy(0.26);
    let phase = n as f32 * (TAU / 8.);
    let height = 17.5 + 1.6 * phase.cos();
    let nose = height + 12. + 2. * (phase - 0.7).sin();
    let mut m = Model::new()
        .shadow([0., 0.], [8., 17.])
        .ellipsoid([0., 0., height], [5.3, 12.4, 6.6], hide)
        .ellipsoid([0., 10., height + 1.], [4.3, 3.6, 4.7], BONE)
        .capsule([0., -7., height], [0., -14., nose - 1.], 4.6, hide)
        .capsule([0., -12., height], [0., -16., nose - 3.], 2.7, BONE)
        .ellipsoid([0., -15., nose], [3.6, 4.2, 3.9], hide)
        .capsule([0., -17., nose], [0., -21., nose - 2.], 2.2, hide)
        .ellipsoid([0., -22., nose - 2.], [1.9, 1.4, 1.6], COAL);
    for side in [-1., 1.] {
        let x = 3.1 * side;
        m = m
            .ellipsoid([x, -17., nose + 0.6], [0.8, 1., 1.], COAL)
            .capsule([x, -14., nose + 1.], [x * 2., -11., nose + 5.], 1.3, hide)
            .capsule(
                [x * 0.7, -16., nose + 3.],
                [x * 2.5, -10., nose + 12.],
                1.2,
                BONE,
            )
            .capsule(
                [x * 2.4, -10., nose + 12.],
                [x * 3., -14., nose + 16.],
                1.,
                BONE,
            )
            .capsule(
                [x * 1.5, -13., nose + 8.],
                [x * 2.1, -19., nose + 11.],
                1.,
                BONE,
            );
        for end in [-1., 1.] {
            let a = phase + side * 0.52 + end * 1.25;
            let hip = [x, end * 7.5, height];
            let knee = [x, hip[1] + 4. * a.sin() + 2.3 * end, height - 7.5];
            let foot = [x, hip[1] + 8.2 * a.sin(), 1.7 + (1. - a.cos()) * 2.5];
            m = m
                .capsule(hip, knee, 2.4, hide)
                .capsule(knee, foot, 1.3, COAL)
                .ellipsoid(foot, [1.5, 2., 1.6], COAL);
        }
    }
    m
}

// A trussed wind pump stands over the ruins of a snowed-in mail shed. The
// three faded stripes on each tip become a single dotted line at speed.
fn windmill() -> Model {
    let slats = textured(TEAL, Texture::Folds(4.)).rusty(0.39);
    let mut m = Model::new()
        .cuboid([-24., -27., 0.], [24., 29., 7.], GRAVEL)
        .cuboid([-23., -21., 6.], [21., 24., 32.], slats)
        .cuboid([21., -12., 7.], [23., 5., 27.], COAL)
        .cuboid([23., -10., 19.], [24., 3., 24.], LIGHT)
        .cuboid([-27., -26., 32.], [26., 28., 36.], PALE_RAIL)
        .cuboid([-13., -15., 90.], [14., 15., 95.], PAINT)
        .cylinder([-12., 0., 105.], 0, 10., 35., slats)
        .cylinder([16., 0., 105.], 0, 11., 7., FRAME)
        .cylinder([-8., 0., 114.], 2, 2., 5., NEON)
        .capsule([-7., 0., 105.], [-45., 0., 105.], 1.7, IRONWORK)
        .cuboid([-47., -1., 93.], [-30., 1., 116.], PAINT)
        .cuboid([-42., -1.6, 94.], [-39., 1.6, 115.], PALE_RAIL);
    for side in [-1., 1.] {
        for e in [-1., 1.] {
            m = m.capsule(
                [side * 19., e * 20., 36.],
                [side * 9., e * 9., 94.],
                2.5,
                EDGE,
            );
            for j in 0..3 {
                let w = 19. - 3.5 * j as f32;
                let z = 37. + j as f32 * 18.;
                m = m.capsule(
                    [side * w, e * w, z],
                    [side * (w - 3.5), -e * (w - 3.5), z + 18.],
                    1.25,
                    IRONWORK,
                );
                m = m.capsule(
                    [side * w, e * w, z],
                    [-side * (w - 3.5), e * (w - 3.5), z + 18.],
                    1.25,
                    IRONWORK,
                );
            }
        }
        m = m.cuboid(
            [18., side * 16. - 2., 1.],
            [25., side * 16. + 2., 35.],
            FRAME,
        );
    }
    m
}

fn blades(n: u8) -> Model {
    let mut m = Model::new()
        .cylinder([-4., 0., 0.], 0, 8., 9., PAINT)
        .cylinder([5., 0., 0.], 0, 3.8, 1., LIGHT);
    for i in 0..3 {
        let [a, b] = circle(i * 8 + n as usize, 24);
        let point = |r: f32, w: f32| [0., a * r - b * w, b * r + a * w];
        m = m
            .capsule(point(4., 0.), point(27., 0.), 3., RUSTED)
            .capsule(point(15., 0.), point(38., -3.), 4.6, PALE_RAIL)
            .capsule(point(37., -3.), point(53., -6.), 3.8, PALE_RAIL)
            .capsule(point(52., -6.), point(58., -7.), 3.4, PAINT)
            .capsule(point(59., -7.), point(61., -7.3), 2.9, PALE_RAIL)
            .capsule(point(62., -7.6), point(65., -8.), 2.6, PAINT);
    }
    m
}

// The night diner. A fox runs on a frame of incandescent bulbs over a row
// of counter seats. Its tail, ears and four feet are on separate circuits.
fn diner() -> Model {
    let teal = textured(TEAL, Texture::Plates(12., 8.)).rusty(0.1);
    let dark = textured(HULL, Texture::Folds(2.)).grimy(0.7);
    let mut m = Model::new()
        .cuboid([-32., -61., 0.], [29., 62., 8.], GRAVEL)
        .cuboid([-29., -55., 8.], [20., 56., 42.], teal)
        .cuboid([20., -50., 22.], [21., 24., 38.], LIGHT)
        .cuboid([20., 30., 8.], [22., 48., 40.], RUSTED)
        .cuboid([22., 32., 21.], [23., 46., 37.], FROST)
        .cuboid([20., -55., 17.], [27., 53., 20.], PAINT)
        .cuboid([-24., 56., 20.], [17., 57., 38.], LIGHT)
        .cuboid([-35., -61., 41.], [32., 61., 47.], PAINT)
        .cuboid([32., -59., 43.], [33., 60., 45.], NEON)
        .cuboid([-33., 60., 43.], [33., 61., 45.], NEON)
        .cuboid([-33., -60., 47.], [32., 61., 50.], PALE_RAIL)
        .cuboid([-8., -52., 61.], [5., 53., 115.], IRONWORK)
        .cuboid([5., -49., 64.], [6., 50., 112.], dark)
        .cuboid([-9., -54., 114.], [8., 55., 119.], PALE_RAIL);
    for side in [-1., 1.] {
        let y = side * 37.;
        m = m
            .cuboid([-5., y - 2., 49.], [1., y + 2., 63.], EDGE)
            .capsule([-28., y, 48.], [-5., y, 91.], 2., RUSTED)
            .cuboid(
                [-4. + side * 9., 57., 18.],
                [-1. + side * 9., 58., 39.],
                EDGE,
            );
        for i in 0..13 {
            let at = [7., -47. + i as f32 * 8., 87.5 + side * 22.];
            m = m.cylinder(
                at,
                0,
                1.4,
                1.6,
                if (i + (side > 0.) as usize).is_multiple_of(3) {
                    NEON
                } else {
                    FROST
                },
            );
        }
    }
    for i in 0..6 {
        let y = -48. + i as f32 * 12.;
        m = m
            .cuboid([21., y, 20.], [23., y + 2., 40.], EDGE)
            .cylinder([30., y + 5., 3.], 2, 1.5, 10., EDGE)
            .cylinder([30., y + 5., 12.], 2, 4., 2., PAINT);
    }
    m
}

fn neon_fox(n: u8) -> Model {
    let frame = TAU * n as f32 / 8.;
    let bounce = 3. * frame.sin();
    let mut m = Model::new();
    let mut line = |from: [f32; 2], to: [f32; 2], r: f32, paint| {
        let p = |[y, z]: [f32; 2]| [0., y, z + bounce];
        m = std::mem::take(&mut m).capsule(p(from), p(to), r, paint);
    };
    line([-14., 1.], [9., 3.], 5., NEON);
    line([-11., 3.], [-20., 8.], 5., NEON);
    line([-18., 7.], [-23., 14.], 2., NEON);
    line([-21., 7.], [-26., 5.], 3.7, LIGHT);
    line([-26., 5.], [-30., 6.], 1.7, FROST);
    line([8., 3.], [20., 5.], 4., NEON);
    let wave = (frame - 0.8).cos() * 6.;
    line([20., 5.], [29., 7. + wave], 4., NEON);
    line([29., 7. + wave], [38., 10. + wave], 2.7, LIGHT);
    for i in 0..4 {
        let end = if i < 2 { -1. } else { 1. };
        let t = frame + (i % 2) as f32 * 2.6 + end;
        let hip = [end * 10., 2.];
        let foot = [end * 12. + 12. * t.sin(), -12. + t.cos() * 3.];
        let knee = [hip[0] + end * 3. + t.sin() * 6., -5.];
        let colour = if i % 2 == 0 { LIGHT } else { NEON };
        line(hip, knee, 2.4, NEON);
        line(knee, foot, 1.8, colour);
    }
    m.cylinder([2., -20., 8. + bounce], 0, 1.5, 4., COAL)
}

// Submarine stuck in the pack. The conning tower has sheared ice against
// it and the folding planes are half buried. Its periscope still works.
fn submarine() -> Model {
    let paint = textured(HULL, Texture::Plates(14., 6.))
        .grimy(0.35)
        .snowed(0.63);
    let mut m = Model::new()
        .ellipsoid([0., 0., -13.], [44., 115., 38.], paint)
        .ellipsoid([0., -16., 14.], [16., 72., 11.], paint)
        .cuboid([-14., -19., 16.], [14., 24., 67.], paint)
        .cylinder([0., -17., 16.], 2, 14., 51., paint)
        .cuboid([-16., -21., 65.], [16., 25., 70.], PALE_RAIL)
        .cylinder([0., -19., 66.], 2, 16., 4., PALE_RAIL)
        .cuboid([-12., -16., 70.], [12., 22., 73.], IRONWORK)
        .cylinder([-5., 13., 73.], 2, 2., 35., IRONWORK)
        .cylinder([-5., 13., 107.], 2, 2.4, 5., NEON)
        .cylinder([0., -10., 72.], 2, 6., 11., IRONWORK)
        .cuboid([-13., -23., 52.], [15., 24., 56.], PAINT)
        .cuboid([-37., -88., 2.], [37., -75., 7.], paint)
        .cuboid([-4., 74., 0.], [4., 102., 27.], paint)
        .cuboid([-4., 80., 25.], [4., 102., 35.], paint)
        .capsule([0., 73., 2.], [0., 86., 31.], 4., paint);
    for side in [-1., 1.] {
        m = m
            .cuboid(
                [side * 27. - 15., -16., 38.],
                [side * 27. + 15., -4., 44.],
                paint,
            )
            .cuboid(
                [side * 41. - 2., -16., 38.],
                [side * 41. + 2., -4., 44.],
                PAINT,
            );
        for i in 0..4 {
            let y = 5. + i as f32 * 11.;
            m = m
                .cylinder([side * 15., y, 14.], 2, 4.2, 9., RUSTED)
                .cylinder([side * 15., y, 21.], 2, 3.8, 2.2, PALE_RAIL);
        }
        // Ice pushed out and up in long, overlapping flakes.
        for i in 0..13 {
            let v = i as f32 / 12.;
            let x = (19. + 20. * (v * std::f32::consts::PI).sin()) * side;
            let y = -83. + i as f32 * 14.;
            let h = [6., 17., 11., 21., 9.][(i + (side > 0.) as usize) % 5];
            m = m
                .ellipsoid([x, y, 1.], [12., 14., h * 0.58], CRYSTAL)
                .capsule([x, y, 0.], [x - 8. * side, y - 4., h], 6., CRYSTAL);
        }
    }
    for i in 0..5 {
        let y = -17. + i as f32 * 8.;
        m = m.cuboid(
            [14., y, 59.],
            [15., y + 6., 63.],
            if i == 3 { COAL } else { FROST },
        );
    }
    m
}

fn scope() -> Model {
    Model::new()
        .cylinder([0., 0., -38.], 2, 3., 39., PALE_RAIL)
        .cylinder([0., 0., -15.], 2, 3.3, 4., PAINT)
        .cylinder([-4., 0., 0.], 0, 6., 13., IRONWORK)
        .cylinder([8., 0., 0.], 0, 5., 3., COPPER)
        .cylinder([11., 0., 0.], 0, 4., 1., FROST)
}

// A high voltage test rig. The inside faces of its two combs are polished
// bare and the river stones beneath them have fused into a glass bed.
fn conductor() -> Model {
    let porcelain = textured(PAPER, Texture::Eaten(PALE, 0.12)).snowed(0.3);
    let mut m = Model::new()
        .cuboid([-32., -80., 0.], [31., 80., 8.], SANDSTONE)
        .cuboid([-22., -73., 8.], [20., 73., 14.], SLATE)
        .cuboid([-9., -31., 14.], [9., 31., 16.], plain(GLASS));
    for e in [-1., 1.] {
        let y = e * 52.;
        m = m
            .cuboid([-17., y - 17., 12.], [17., y + 17., 34.], IRONWORK)
            .cylinder([0., y, 30.], 2, 11., 82., porcelain)
            .ellipsoid([0., y, 106.], [17., 17., 14.], COPPER)
            .cylinder([0., y, 110.], 2, 8., 9., PALE_RAIL)
            .cuboid([-25., y - 19., 31.], [-13., y + 19., 101.], IRONWORK)
            .capsule([-20., y, 100.], [0., y, 109.], 6., COPPER);
        for i in 0..5 {
            let z = 39. + 12. * i as f32;
            m = m
                .cylinder([0., y, z], 2, 14., 4., SLATE)
                .cylinder([0., y, z + 4.], 2, 12., 3., ARC)
                .capsule([0., y, z], [0., 30. * e, z], 2., COPPER)
                .ellipsoid([0., 28. * e, z], [4.; 3], PALE_RAIL);
        }
        for i in 0..4 {
            let c = y - 13. + 8. * i as f32;
            m = m.cuboid(
                [17., c, 17.],
                [19., c + 5., 26.],
                if i == 0 { FROST } else { ARC },
            );
        }
    }
    m
}

fn discharge(n: u8) -> Model {
    let mut m = Model::new();
    let mut last = [0., -28., 0.];
    for i in 1..=9 {
        let mut p = [0., -28. + i as f32 * 56. / 9., 0.];
        if i < 9 {
            let [x, z] = circle((i * 5 + n as usize * 3) % 11, 11);
            p[0] = x * 3.;
            p[2] = z * 6.;
        }
        m = m.capsule(last, p, 1.4, if i % 3 == 0 { FROST } else { ARC });
        if i == 3 || i == 6 {
            m = m.capsule(p, [p[0] + 4., p[1] + 6., p[2] + 9.], 0.7, FROST);
        }
        last = p;
    }
    m
}
