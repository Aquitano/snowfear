//! The attachment moves independently of the snow-covered building.
//! Keep the hinge in model space so the isometric and first person
//! views share the same moving part.

use super::*;

impl Shelter {
    pub fn hinge(self) -> [f32; 3] {
        match self {
            Forge => [14., 3., 22.],
            Lathe => [23., -5., 51.],
            ColdRoom => [10., 0., 50.],
            Shunter => [-13., -14., 61.],
            Kiln => [-4., 15., 12.],
            Apiary => [11., 6., 38.],
            TeaHouse => [21., 1., 35.],
            Kitchen => [-3., -4., 30.],
            Kiosk => [18., -3., 22.],
            Baths => [5., -5., 38.],
            Incubator => [0., 3., 33.],
        }
    }
}

pub(super) fn part(kind: Shelter, pose: u8) -> Model {
    let light = fittings::glass(kind, true);
    let at = usize::from(pose);
    let phase = TAU * f32::from(pose) / 8.;
    let axis = Vec2::from_angle(phase);
    let mut m = Model::body();
    match kind {
        Forge => {
            // A long lift, a short hang and the quick downstroke.
            let angle: f32 = [-0.09, 0.07, 0.33, 0.67, 1., 1.14, 1.1, 0.58][at];
            let (s, c) = angle.sin_cos();
            let tip = Vec3::new(0., -14. * c, 14. * s);
            let across = Vec3::new(0., s, c);
            m = m
                .cuboid([-2., -3., -13.], [2., 2., -1.], ENAMEL)
                .cylinder([-3., 0., 0.], 0, 2.4, 6., COPPER)
                .capsule([0., 0., 0.], tip, 1.7, OAK)
                .capsule(tip - across * 1.7, tip + across * 1.7, 2.8, IRONWORK)
                .capsule(
                    tip - across * 2.,
                    tip - across * 2.7,
                    2.45,
                    if at == 0 { light } else { EDGE },
                );
        }
        Lathe => {
            // Flywheel on the outer face, crank pin travelling in the rim.
            let ray = |a: f32| {
                let v = Vec2::from_angle(phase + a) * 6.8;
                Vec3::new(0., v.x, v.y)
            };
            for i in 0..8 {
                let a = TAU * i as f32 / 8.;
                let end = ray(a);
                m = m.capsule(end, ray(a + TAU / 8.), 0.95, COPPER);
                if i % 2 == 0 {
                    m = m.capsule(Vec3::ZERO, end, 0.82, FRAME);
                }
            }
            m = m.cylinder([-0.5, 0., 0.], 0, 2., 2., EDGE).capsule(
                ray(0.),
                ray(0.) + Vec3::X * 2.,
                1.24,
                light,
            );
        }
        ColdRoom => {
            // A short pitch to the blades. Each tip catches the edge light.
            for i in 0..3 {
                let d = Vec2::from_angle(phase + i as f32 * TAU / 3.);
                let end = d * 6.7;
                let tip = end + d.perp() * 1.7;
                m = m
                    .capsule([0., 0., 0.], [end.x, 0., end.y], 1., COPPER)
                    .capsule([d.x * 3., 0.2, d.y * 3.], [tip.x, 0.9, tip.y], 1.7, EDGE)
                    .ellipsoid([tip.x, 1.7, tip.y], [1.24; 3], light);
            }
            m = m.cylinder([0., 0., 0.], 1, 2.1, 2.6, IRONWORK);
        }
        Shunter => {
            let angle: f32 = [-0.12, 0., 0.16, 0.4, 0.6, 0.75, 0.88, 0.94][at];
            let (s, c) = angle.sin_cos();
            for i in 0..10 {
                let d = i as f32 * 2.5;
                let plank = if i == 2 || i == 8 { BONE } else { PAINT };
                m = m.capsule(
                    [d * c, 0., d * s],
                    [(d + 3.) * c, 0., (d + 3.) * s],
                    2.65,
                    plank,
                );
            }
            let aspect = if at > 5 {
                textured(JADE, Texture::Glowing)
            } else {
                STRIKER
            };
            m = m
                .cylinder([0., 0., 0.], 1, 5.3, 3., IRONWORK)
                .cylinder([0., 3., 0.], 1, 3.8, 1.3, aspect)
                .cylinder([24. * c, 1., 24. * s], 1, 1.4, 2., light);
        }
        Kiln => {
            for i in 0..4 {
                let x = -5.7 + i as f32 * 3.8;
                let f = (phase * 2. + i as f32 * 2.12).sin();
                let top = 6. + 3. * f;
                m = m.ellipsoid([x, 0., 0.], [1.4, 1.3, 3.4], HOT).capsule(
                    [x, 0., 1.5],
                    [x + axis.y, 0., top],
                    0.87,
                    light,
                );
            }
            for i in 0..5 {
                let lift = ((at + 3 * i) % 8) as f32;
                m = m.ellipsoid(
                    [
                        i as f32 * 3. - 6. + axis.x * 1.4,
                        lift * 0.42,
                        lift * 2. + 7.,
                    ],
                    [0.84; 3],
                    HOT,
                );
            }
        }
        Apiary => {
            for i in 0..5 {
                let t = phase + i as f32 * TAU / 5.;
                let d = Vec2::from_angle(t);
                let r = 9. + i as f32 * 1.5;
                let body = Vec3::new(
                    d.x * r - 3.,
                    d.y * r,
                    (2. * t).sin() * 3.7 + i as f32 * 2.5 - 2.,
                );
                let ahead = d.perp().extend(0.);
                let flap = if (at + i) % 2 == 0 { 1.8 } else { 0.65 };
                m = m.ellipsoid(body, [1.72, 1.44, 1.34], light).ellipsoid(
                    body + ahead * 1.46,
                    [0.95; 3],
                    BLACK,
                );
                for s in [-1., 1.] {
                    let tip = body + (d * s * 1.66).extend(flap);
                    m = m.capsule(body + Vec3::Z, tip, 0.78, BONE);
                }
            }
        }
        TeaHouse => {
            // A breeze lifts the end of the painted fabric.
            m = m.cuboid([-1., -3., 0.], [13., 0., 2.], OAK);
            for j in 0..8 {
                let y = (j as f32 * 0.38 + phase).sin() * j as f32 * 0.52;
                let z = -2.5 * j as f32;
                let print = if j == 5 { BONE } else { PAINT };
                m = m.cuboid([4., y - 2., z - 2.6], [12., y, z], print);
                if (1..=3).contains(&j) {
                    m = m.cuboid([7., y, z - 2.5], [9., y + 0.9, z], light);
                }
            }
        }
        Kitchen => {
            let lift = axis.y.max(0.) * 4.3;
            let bowl = Vec3::new(axis.x * 6., axis.y * 6., 1. + lift);
            m = m
                .ellipsoid(bowl, [3., 3., 1.5], COPPER)
                .ellipsoid(bowl + Vec3::Z, [2.8, 2.8, 0.75], light)
                .capsule(
                    bowl,
                    [13. + axis.x * 2., 10. + axis.y * 4., 11. + lift],
                    1.18,
                    OAK,
                );
            for i in 0..4 {
                let age = ((i * 3 + at) % 8) as f32;
                let [x, y] = circle(i, 4);
                m = m.ellipsoid(
                    [x * 6., y * 5., 1. + age * 0.39],
                    [1.7 - 0.14 * age; 3],
                    BONE,
                );
            }
        }
        Kiosk => {
            // The leading edge lifts, then rolls all the way over.
            let turn = phase * 0.5;
            for k in 0..5 {
                let angle = turn - (k as f32 * 0.16 * turn.sin());
                let x = 3. * k as f32 * angle.cos();
                let z = 3. * k as f32 * angle.sin();
                m = m.capsule([0., x, z], [6., x, z], 1.7, BONE);
                if k % 2 == 1 {
                    m = m.capsule(
                        [1., x, z + 1.55],
                        [5., x, z + 1.55],
                        0.58,
                        if k == 3 { PAINT } else { BLACK },
                    );
                }
            }
        }
        Baths => {
            // The stream starts at the lip of the pipe. A broken ring
            // travels across the pool under each falling bead.
            for i in 0..7 {
                let u = i as f32 / 6.;
                let x = 0.56 * (phase + u * 5.).sin();
                let r = 1.27 + 0.46 * (phase * 2. + u * 6.).cos();
                m = m.capsule(
                    [x, u * 3., -u * 16.],
                    [x, u * 3. + 0.7, -u * 16. - 2.4],
                    r,
                    light,
                );
            }
            for i in 0..12 {
                let [x, y] = circle(i, 12);
                let r = 2. + at as f32 * 0.87;
                m = m.ellipsoid([x * r, y * r + 3., -18.], [1.13, 0.82, 0.58], BONE);
            }
        }
        Incubator => {
            for (i, x) in [-13., 0., 13.].into_iter().enumerate() {
                let lift = 1.24 * (phase + i as f32).sin();
                for j in 0..4 {
                    let [u, v] = circle(j, 4);
                    let end = [x + u * 4.3, v * 4.3, lift + 2.];
                    m = m.capsule([x, 0., 0.], end, 1.34, if i == 1 { light } else { BONE });
                }
                m = m.ellipsoid(
                    [x, 0., 2. + lift],
                    [2.25; 3],
                    textured(LEMON, Texture::Glowing),
                );
            }
        }
    }
    m
}
