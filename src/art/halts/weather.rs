//! At street level one sees the underside of the cornice, the broken ends
//! of the walls and the ice that has worked its way under the coping.
use super::*;

const TIN: Material = plain(HULL).rusty(0.52).grimy(0.68);
const OAK: Material = plain(WOOD).grimy(0.72);
const ICE_EDGE: Material = plain(RIME).grimy(0.25);

pub(super) fn trim(mut m: Model, ruin: Ruin, arms: u8, kind: WallKind, worn: u8, h: f32) -> Model {
    let sealed = matches!(ruin, Ruin::Station | Ruin::Institute);
    let wood = ruin == Ruin::Log;
    let trim = match ruin {
        Ruin::Log => OAK,
        Ruin::Brick | Ruin::Shop => plain(STONE).grimy(0.83),
        Ruin::Station | Ruin::Institute => plain(LINING).grimy(0.36),
        _ => TIN,
    };
    let coping = if sealed { trim } else { DRIFTED };
    let mut rng = fastrand::Rng::with_seed(733 * arms as u64 + u64::from(worn) * 55 + ruin as u64);
    if kind == WallKind::Broken {
        let rib = if wood { OAK } else { TIN };
        for x in [-2.7, 0.6, 2.4] {
            let z = h * 0.5 + rng.f32() * 6.;
            m = m.capsule([x, -2., 6.], [x, -1.5, z], 0.54, rib).capsule(
                [x, -1.5, z],
                [x + 2.4, -3., z + 3.8],
                0.48,
                rib,
            );
        }
        for i in 0..5 {
            let x = rng.f32() * 13. - 6.5;
            let y = if i % 2 == 0 { -5. } else { 5. };
            m = m.ellipsoid(
                [x, y, 0.],
                [3.8, 2.2, 1.4 + rng.f32() * 3.1],
                trim.snowed(0.63),
            );
        }
        return m;
    }

    // One corner post carries both runs of coping. Do not thicken a whole wall
    // into the walkable strip along it.
    if !matches!(arms, 3 | 12) {
        m = m
            .cuboid([-4.9, -4.9, 0.], [4.9, 4.9, h], trim)
            .cuboid([-5.7, -5.7, 0.], [5.7, 5.7, 9.], TIN)
            .cuboid([-6., -6., 8.], [6., 6., 10.], trim)
            .cuboid([-5.55, -5.55, h - 9.], [5.55, 5.55, h - 5.], TIN)
            .cuboid([-6.6, -6.6, h - 5.], [6.6, 6.6, h + 1.], trim)
            .cuboid([-7., -7., h + 1.], [7., 7., h + 3.], coping);
        if wood {
            // Alternating round ends of the interlocked logs.
            for course in 0..7 {
                let z = 5. + course as f32 * 7.;
                let axis = course % 2;
                let mut start = [0., 0., z];
                start[axis] = -6.6;
                m = m.cylinder(start, axis, 3.33, 13.2, plain(DARK_WOOD));
                start[axis] -= 0.22;
                m = m.cylinder(start, axis, 2.75, 13.64, OAK);
            }
        }
        return m;
    }

    let point = |a, b, z| if arms == 3 { [a, b, z] } else { [b, a, z] };
    m = m
        .cuboid(point(-8., -5., 0.), point(8., 5., 5.6), trim)
        .cuboid(point(-8., -4.65, h - 6.4), point(8., 4.65, h - 2.), TIN)
        .cuboid(point(-8., -5.7, h - 3.6), point(8., 5.7, h + 1.6), trim)
        .cuboid(point(-8., -6., h + 1.45), point(8., 6., h + 3.1), coping);
    if kind == WallKind::Window {
        let (sill, top) = ruin.opening(h);
        for x in [-6.9, 6.9] {
            m = m.cuboid(
                point(x - 0.76, -4.65, sill),
                point(x + 0.76, 4.65, top),
                trim,
            );
        }
        m = m
            .cuboid(point(-7.88, -5.5, sill - 2.), point(7.88, 5.5, sill), trim)
            .cuboid(point(-7.88, -5.6, top), point(7.88, 5.6, top + 2.6), trim)
            .cuboid(
                point(-2., -5.85, top + 0.1),
                point(2., 5.85, top + 4.2),
                TIN,
            );
    } else if wood {
        // The twist in each log catches a little snow above the chinking.
        for course in 1..7 {
            let z = 3.5 + course as f32 * 7.;
            let surface = plain(DARK_WOOD).grimy(0.74);
            for side in [-1., 1.] {
                m = m.cylinder(
                    point(-8., side * 2.04, z),
                    usize::from(arms == 12),
                    3.04,
                    16.,
                    surface,
                );
            }
        }
    }

    if !sealed && worn != 0 {
        let side = if worn == 2 { -1. } else { 1. };
        let start = rng.f32() * 6. - 6.;
        for i in 0..4 {
            let a = start + i as f32 * 1.65;
            let long = 3.0 + rng.f32() * 8.4;
            m = m.turned(
                point(a, 5.86 * side, h + 2.4),
                &[[0., 0., -long], [0.48, 0.48, -long * 0.38], [1., 1., 0.]],
                ICE_EDGE,
            );
        }
        let wide = if arms == 3 {
            [8.6, 2.8, 4.3]
        } else {
            [2.8, 8.6, 4.3]
        };
        m = m.ellipsoid(point(start, 5.1 * side, 0.), wide, DRIFTED);
    }
    m
}
