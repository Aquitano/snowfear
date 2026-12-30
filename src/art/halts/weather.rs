//! At street level one sees the underside of the cornice, the broken ends
//! of the walls and the ice that has worked its way under the coping.
use super::*;

const TIN: Material = plain(HULL).rusty(0.52).grimy(0.68);
const OAK: Material = plain(WOOD).grimy(0.72);
const ICE_EDGE: Material = plain(RIME).grimy(0.25);

pub(super) fn trim(mut m: Model, ruin: Ruin, arms: u8, kind: WallKind, worn: u8) -> Model {
    let h = ruin.height(arms);
    let sealed = matches!(ruin, Ruin::Station | Ruin::Institute);
    let wood = ruin == Ruin::Log;
    let trim = match ruin {
        Ruin::Log => OAK,
        Ruin::Brick | Ruin::Shop => plain(STONE).grimy(0.83),
        Ruin::Station | Ruin::Institute => plain(LINING).grimy(0.36),
        _ => TIN,
    };
    let coping = if sealed { trim } else { DRIFTED };
    let log = textured(DARK_WOOD, Texture::Log);
    let mut rng = fastrand::Rng::with_seed(733 * arms as u64 + u64::from(worn) * 55 + ruin as u64);
    if kind == WallKind::Broken {
        let rib = if wood { OAK } else { TIN };
        for x in [-2.7, 0.6, 2.4] {
            let z = h * 0.5 + rng.f32() * 6.;
            let bend = [x, -1.5, z];
            m = m.capsule([x, -2., 6.], bend, 0.54, rib);
            m = m.capsule(bend, [x + 2.4, -3., z + 3.8], 0.48, rib);
        }
        for i in 0..5 {
            let x = rng.f32() * 13. - 6.5;
            let y = if i % 2 == 0 { -5. } else { 5. };
            let heap = [3.8, 2.2, 1.4 + rng.f32() * 3.1];
            m = m.ellipsoid([x, y, 0.], heap, trim.snowed(0.63));
        }
        return m;
    }

    // One corner post carries both runs of coping. Do not thicken a whole wall
    // into the walkable strip along it.
    if !matches!(arms, 3 | 12) {
        for (half, low, high, stuff) in [
            (4.9, 0., h, trim),
            (5.7, 0., 9., TIN),
            (6., 8., 10., trim),
            (5.55, h - 9., h - 5., TIN),
            (6.6, h - 5., h + 1., trim),
            (7., h + 1., h + 3., coping),
        ] {
            m = m.cuboid([-half, -half, low], [half, half, high], stuff);
        }
        if wood {
            // Alternating round ends of the interlocked logs.
            for course in 0..7 {
                let z = 5. + course as f32 * 7.;
                let axis = course % 2;
                let mut start = [0., 0., z];
                start[axis] = -6.82;
                m = m.cylinder(start, axis, 3.33, 13.64, log);
            }
        }
        return m;
    }

    let point = |a, b, z| if arms == 3 { [a, b, z] } else { [b, a, z] };
    // From one end of the tile to the other, or a piece of that, and so far out on both sides.
    let band = |m: Model, [from, to]: [f32; 2], out: f32, [low, high]: [f32; 2], stuff| {
        m.cuboid(point(from, -out, low), point(to, out, high), stuff)
    };
    const ALL: [f32; 2] = [-8., 8.];
    m = band(m, ALL, 5., [0., 5.6], trim);
    m = band(m, ALL, 4.65, [h - 6.4, h - 2.], TIN);
    m = band(m, ALL, 5.7, [h - 3.6, h + 1.6], trim);
    m = band(m, ALL, 6., [h + 1.45, h + 3.1], coping);
    if kind == WallKind::Window {
        const FRAME: [f32; 2] = [-7.88, 7.88];
        let (sill, top) = ruin.opening(h);
        for x in [-6.9, 6.9] {
            m = band(m, [x - 0.76, x + 0.76], 4.65, [sill, top], trim);
        }
        m = band(m, FRAME, 5.5, [sill - 2., sill], trim);
        m = band(m, FRAME, 5.6, [top, top + 2.6], trim);
        m = band(m, [-2., 2.], 5.85, [top + 0.1, top + 4.2], TIN);
    } else if wood {
        // The twist in each log catches a little snow above the chinking.
        let along = usize::from(arms == 12);
        for course in 1..7 {
            let z = 3.5 + course as f32 * 7.;
            for y in [-2.04, 2.04] {
                let surface = plain(DARK_WOOD).grimy(0.74);
                m = m.cylinder(point(-8., y, z), along, 3.04, 16., surface);
            }
        }
    }

    if !sealed && worn != 0 {
        let side = if worn == 2 { -1. } else { 1. };
        let start = rng.f32() * 6. - 6.;
        for i in 0..4 {
            let a = start + i as f32 * 1.65;
            let long = 3.0 + rng.f32() * 8.4;
            let spike = [(-long, 0.), (-long * 0.38, 0.48), (0., 1.)];
            m = m.round(point(a, 5.86 * side, h + 2.4), &spike, ICE_EDGE);
        }
        m = m.ellipsoid(point(start, 5.1 * side, 0.), point(8.6, 2.8, 4.3), DRIFTED);
    }
    m
}
