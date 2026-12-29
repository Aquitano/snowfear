//! The worn floor of each square, in pixels from the feet of the landmark.
//! Marked working tiles and the rear service route always go on top.

use crate::{
    art::{
        palette::*,
        raster::{Ramp, mix, tone},
    },
    stops::Stop,
};
use bevy::prelude::*;

pub(super) fn forecourt(stop: Stop, p: Vec2, grit: f32, snow: f32) -> Option<u32> {
    use Stop::*;
    let [x, y] = p.to_array();
    let [u, v] = p.abs().to_array();
    let edge = u.max(v);
    if edge > 160. {
        return None;
    }
    let wear = 0.6 * grit - 0.3;
    let ground = |base: Ramp, light: f32| tone(&base, light + wear);
    let seam = |at: f32, width: f32| at.rem_euclid(width) < 1.;
    let stripe = |at: f32, distance: f32| (at - distance).abs() < 1.15;
    let dashed = |at: f32, length: f32| at.rem_euclid(length) < length * 0.55;
    let tile = |x: f32, y: f32, w: f32| ((x / w).floor() as i32 + (y / w).floor() as i32) % 2 == 0;
    let faded = grit > 0.89;
    let rim = |base: Ramp| ground(base, if faded { 1.25 } else { 2.45 });
    let metal = |t: f32| ground(IRON, if seam(t, 6.) { 1.4 } else { 2.4 });
    let ice = |delta: f32| ground(ICE, 1.25 + 0.88 * snow + delta);
    let wood = |t: f32| ground(WOOD, if seam(t, 7.) { 1. } else { 2.45 + 0.26 * snow });
    let radius = p.length();
    let apron = match stop {
        // The movie plays across a stone strip inlaid like a reel of film.
        // Leave the middle dark so the speeding figure stands out at night.
        Boulevard if (y - 96.).abs() < 19. && u < 95. => {
            let frame = (y - 96.).abs();
            if stripe(frame, 18.) || stripe(u, 92.) {
                rim(BRASS)
            } else if (12.0..15.).contains(&frame) && dashed(x, 8.) {
                ground(PAPER, 2.45)
            } else if frame > 10. {
                ground(HULL, 1.12)
            } else if seam(x + 12., 24.) {
                ground(IRON, 0.91)
            } else {
                ground(TEAL, 1.6)
            }
        }
        // A red runner flanked by brass key borders and a terrazzo pavement.
        Boulevard if (30.0..137.).contains(&y) && (x - 3.).abs() < 30. => {
            let across = (x - 3.).abs();
            let star = (y.rem_euclid(28.) - 14.).abs();
            if stripe(across, 23.)
                || stripe(across, 28.)
                || (across * 0.65 + star.min(across) * 2. + star * 0.65 < 5.2 && !faded)
            {
                rim(LEMON)
            } else if across > 23. {
                ground(LEATHER, 1.8)
            } else {
                ground(RED, 3.04 - across * 0.021)
            }
        }
        Boulevard if edge < 91. => {
            if stripe(edge, 86.) || stripe(edge, 80.) {
                rim(BRASS)
            } else if seam(x, 12.) || seam(y, 12.) {
                ground(IRON, 0.8)
            } else if tile(x, y, 12.) {
                ground(PANEL, 1.65)
            } else {
                ground(GLASS, 2.)
            }
        }
        // Lanes of the covered fruit market and the sloped delivery crossings.
        TowerBlock if (68.0..98.).contains(&v) && u < 66. => {
            if x.rem_euclid(11.) < 6. && !faded {
                ground(PAPER, 2.05)
            } else {
                ground(STONE, 1.55)
            }
        }
        TowerBlock if edge < 98. => {
            let h = y + if x.rem_euclid(18.) < 9. { 6. } else { 0. };
            if stripe(edge, 62.) || stripe(edge, 66.) {
                rim(RED)
            } else if seam(x, 9.) || seam(h, 15.) {
                ground(STONE, 1.1)
            } else {
                ground(BRICK, if tile(x, h, 9.) { 2.65 } else { 2.3 })
            }
        }
        Parking if u < 138. && v < 78. => {
            if stripe(v, 56.) || stripe(v, 69.) {
                ground(PANEL, 3.55)
            } else if (54.0..72.).contains(&v) && seam(x, 6.) {
                ground(WOOD, 3.)
            } else if stripe(u + v, 80.) || stripe(u + v, 86.) {
                rim(FLARE)
            } else if v > 49. {
                metal(x)
            } else if u < 78. {
                ground(HULL, if seam(x + y, 11.) { 1.4 } else { 2.15 })
            } else {
                return None;
            }
        }
        // A conveyor with worn chrome rollers, lane numbers and chevrons.
        Yard if v < 49. && u < 155. => {
            if stripe(v, 37.) || stripe(v, 41.) {
                rim(LEMON)
            } else if v > 36. || (v > 29. && (x + v).rem_euclid(14.) < 7.) {
                ground(HULL, 1.5)
            } else if v > 29. {
                rim(OCHRE)
            } else if seam(x, 8.) {
                ground(RUBBER, 1.05)
            } else {
                ground(IRON, 1.85 + x.rem_euclid(8.) * 0.15)
            }
        }
        ColdStore if edge < 99. && u + v < 168. => {
            let pipe = (u - 54.).abs();
            if pipe < 4. && v < 93. {
                ground(BRASS, 3. - pipe * 0.34)
            } else if stripe(u, 73.) && dashed(y, 16.) {
                rim(COLD_LIGHT)
            } else if u < 60. && v < 72. {
                if seam(x, 15.) || seam(y, 15.) {
                    ground(STONE, 0.9)
                } else {
                    ground(TEAL, 1.94 + 0.75 * snow)
                }
            } else {
                ice(0.25)
            }
        }
        Pit if (u < 21. && y > 0.) || radius < 88. => {
            if y > 32. && u < 19. {
                if stripe(u, 12.) {
                    ground(PANEL, 3.2)
                } else if y.rem_euclid(10.) < 3. {
                    wood(x)
                } else {
                    ground(COAL, 2.25)
                }
            } else if stripe(radius, 80.) || stripe(radius, 53.) {
                rim(OCHRE)
            } else if radius < 80. && seam(x, 4.) {
                ground(IRON, 2.4)
            } else {
                ground(COAL, 1.55 + snow)
            }
        }
        Signals if u < 110. && v < 160. => {
            let split = 30. + ((y + 22.) * 0.47).clamp(0., 48.);
            let track = (u - split).abs();
            if track < 14. {
                if stripe(track, 9.) {
                    ground(PANEL, 3.45)
                } else if (y + 1.).rem_euclid(10.) < 4. {
                    wood(x)
                } else {
                    ground(HULL, 2.15)
                }
            } else if edge < 64. {
                metal(x)
            } else {
                return None;
            }
        }
        Halt if edge < 84. => {
            if stripe(edge, 66.) || stripe(edge, 78.) {
                rim(EMBER)
            } else if edge > 66. && (u + v).rem_euclid(13.) < 6. {
                ground(OCHRE, 2.85)
            } else if edge > 66. || seam(x, 16.) || seam(y, 16.) {
                ground(IRON, 1.2)
            } else {
                ground(BRICK, 2.05 + snow * 0.36)
            }
        }
        // A split log deck, paving leaves, wheel race and shipyard slip.
        Village if radius < 92. => {
            if stripe(radius, 76.) || stripe(radius, 71.) {
                rim(BRASS)
            } else if (x + y).abs().min((x - y).abs()) < 2.1 {
                ground(DARK_WOOD, 1.5)
            } else if u > v {
                wood(x)
            } else {
                wood(y)
            }
        }
        Glasshouse if u + v * 0.8 < 116. => {
            let a = ((x + y).rem_euclid(24.) - 12.).abs();
            let b = ((x - y).rem_euclid(24.) - 12.).abs();
            if stripe(u + v * 0.8, 109.) {
                rim(BRASS)
            } else if a + b * 1.7 < 9. {
                ground(LEAF, 2.2 + 0.75 * snow)
            } else if seam(x + y, 24.) || seam(y - x, 24.) {
                ground(TEAL, 1.25)
            } else {
                ground(STONE, 2.3 + 0.22 * snow)
            }
        }
        // The millrace continues under the paddles on the east side.
        Timber if (x - 36.).abs() < 16. || edge < 75. => {
            let river = (x - 36.).abs();
            if river < 10. {
                ice(if seam(x * 0.4 + y, 12.) && !faded {
                    0.65
                } else {
                    -0.5
                })
            } else if stripe(river, 12.) {
                rim(BRASS)
            } else if u < 61. || v < 41. {
                wood(x)
            } else {
                return None;
            }
        }
        Lake if u < 128. && v < 80. => {
            if v > 43. && v < 72. {
                if stripe(v, 46.) || stripe(v, 69.) {
                    rim(OCHRE)
                } else {
                    wood(x)
                }
            } else if v < 43. {
                let score = (v - 23. - (x * 0.04).abs()).abs();
                ice(if score < 2. {
                    -0.72
                } else if score < 4. {
                    0.63
                } else {
                    0.
                })
            } else {
                return None;
            }
        }
        // A ski plane's runners score the runway. The end bars mark a
        // displaced threshold. The mooring has concentric tie-down points.
        Express if v < 65. => {
            if stripe(v, 57.)
                || stripe(v, 61.)
                || (v < 2. && dashed(x, 32.))
                || (u > 121. && u < 143. && v < 46. && dashed(y, 10.))
            {
                if faded {
                    ground(PANEL, 2.)
                } else {
                    ground(PAPER, 2.6)
                }
            } else if (v - 16.).abs() < 3. && x < 97. {
                if stripe(v, 14.) {
                    ground(RIME, 1.65)
                } else {
                    ground(HULL, 1.2)
                }
            } else if stripe(v, 48.) && dashed(x, 18.) {
                rim(LEMON)
            } else {
                ground(STONE, 1.7 + 0.6 * snow)
            }
        }
        Post if radius < 91. => {
            let brace = u.min(v).min((u - v).abs());
            if stripe(radius, 80.) || stripe(radius, 60.) {
                rim(OCHRE)
            } else if brace < 6. && radius > 62. {
                metal(radius)
            } else if brace < 2. {
                ground(BRASS, 2.8)
            } else {
                wood(u.max(v))
            }
        }
        Camp if radius < 95. => {
            if stripe(radius, 75.) || stripe(radius, 82.) || (radius > 84. && u.min(v) < 3.) {
                rim(LEMON)
            } else if seam(x, 23.) || seam(y, 23.) {
                ground(STONE, 1.3)
            } else {
                ground(STONE, 2.15 + snow * 0.38)
            }
        }
        // Snow collects in the lee of the ribs. Oily steel surrounds the
        // auger, with a bright saw-toothed rim around the drilling shaft.
        IceShelf if u + v * 0.45 < 123. && v < 104. => {
            let split = (u - 0.47 * v + 3.0 * ((v / 12.).floor() % 3.) - 34.).abs();
            if split < 1.6 {
                ground(TEAL, 1.4)
            } else if split < 3.6 || (x + y * 0.48).rem_euclid(36.) < 1.4 {
                ground(RIME, 1.85)
            } else {
                ice(0.1)
            }
        }
        Caravan if u < 75. && v < 121. => {
            let arc = (u - 55. + (v * 0.036).powi(2)).abs();
            if arc < 2. || (arc < 10. && dashed(y, 25.)) {
                ground(RIME, 2.3)
            } else if u < 29. && y > 24. {
                wood(y)
            } else {
                ice(-0.15)
            }
        }
        DrillCamp if u.max(v).max((u + v) * 0.707) < 85. => {
            let rim_distance = (u.max(v).max((u + v) * 0.707) - 74.).abs();
            if rim_distance < 6. && (u + v * 1.7).rem_euclid(19.) < 10. {
                rim(LEMON)
            } else if rim_distance < 7. {
                ground(RUBBER, 2.)
            } else if stripe(radius, 56.) {
                rim(COLD_LIGHT)
            } else {
                metal(u + v)
            }
        }
        // The orrery's dial, the radio array's wave pattern and the ward's
        // recessed power trunk all carry violet markings to the console.
        Laboratory if radius < 95. => {
            let a = (x + y).abs().min((x - y).abs()) * 0.71;
            if stripe(radius, 68.) || stripe(radius, 74.) {
                rim(MAP_LIGHT)
            } else if stripe(radius, 87.) || (u.min(v).min(a) < 1.8 && radius > 74.) {
                rim(BRASS)
            } else if (radius > 75. && radius < 83. && (u + v).rem_euclid(7.) < 1.3)
                || seam(x + y, 18.)
                || seam(y - x, 18.)
            {
                ground(DENIM, 1.25)
            } else {
                ground(DENIM, 2.35)
            }
        }
        Array if radius < 112. => {
            let arc = (radius - 14.).rem_euclid(20.);
            if u < v * 0.78 && arc < 2. && !faded {
                rim(MAP_LIGHT)
            } else if u.min(v) < 1.5 || arc < 1. {
                ground(IRON, 2.95)
            } else {
                ground(GLASS, 1.7 + arc * 0.025)
            }
        }
        Ward if edge < 92. => {
            if (v < 8. && u < 21.) || (v < 21. && u < 8.) {
                rim(LEAF)
            } else if stripe(u, 53.) || stripe(v, 71.) {
                rim(MAP_LIGHT)
            } else if (u - 53.).abs() < 7. || (v - 71.).abs() < 7. {
                ground(HULL, 1.2)
            } else if seam(x, 15.) || seam(y, 15.) {
                ground(STONE, 1.65)
            } else if tile(x, y, 15.) {
                ground(PANEL, 2.35)
            } else {
                ground(PANEL, 2.67)
            }
        }
        _ => return None,
    };
    // Broken patches of drift are heavier at the margins. The same noise
    // field crosses the paving and the old map, so it leaves no hard seam.
    let wind = ((snow - 0.48) * 2.4 + (edge - 72.) / 132. + wear * 0.31).clamp(0., 0.8);
    Some(mix(apron, tone(&SNOW, 1.55 + snow), wind))
}
