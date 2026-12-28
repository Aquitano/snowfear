//! The ice that grows over the screen when the player is freezing.

use crate::dice::Dice;
use std::f32::consts::{FRAC_PI_3, SQRT_2};

use bevy::{prelude::*, render::render_resource::TextureFormat};

use crate::{
    art::raster::{image_of, noise},
    cold::Air,
    own::Own,
    run::Run,
    view::Mood,
};

/// Warmth at which the first crystals show.
const FIRST_ICE: f32 = 60.0;
const CREEPS_PER_SECOND: f32 = 0.16;
const MELTS_PER_SECOND: f32 = 0.45;
/// Ice left on the screen while a fire warms the player.
const LEFT_BY_A_FIRE: f32 = 0.55;
/// It grows at once on whoever stands in a frozen car, and faster than outside.
const IN_THE_ICE: f32 = 0.34;
const CREEPS_IN_THE_ICE: f32 = 0.4;

/// Half axes of the oval that never freezes over, as a share of the screen.
const CLEAR: f32 = 0.41;
/// How far the crystals run ahead of the thin film between them.
const CRYSTALS_FIRST: f32 = 0.17;
/// Canvas pixels of the screen edge for each crystal.
const EDGE_PER_CRYSTAL: usize = 11;
/// Size of the flat crystals between them, in canvas pixels.
const PLATE: Vec2 = Vec2::new(17.0, 13.0);
const CLEAR_FOREVER: f32 = 1.0;

pub fn creep(time: Res<Time>, run: Res<Run>, own: Res<Own>, mut mood: ResMut<Mood>) {
    let left = match own.exposure.air {
        Air::ByAFire => LEFT_BY_A_FIRE,
        _ => 1.0,
    };
    let mut goal = ((FIRST_ICE - run.warmth_share()) / FIRST_ICE).clamp(0.0, 1.0) * left;
    let mut creeps = CREEPS_PER_SECOND;
    if own.exposure.air == Air::Frozen {
        goal = IN_THE_ICE + (1.0 - IN_THE_ICE) * goal;
        creeps = CREEPS_IN_THE_ICE;
    }
    let dt = time.delta_secs();
    mood.cold += (goal - mood.cold).clamp(-MELTS_PER_SECOND * dt, creeps * dt);
}

struct Pane {
    size: Vec2,
    /// The cold at which the ice reaches each pixel, and how bright it is there.
    ice: Vec<(f32, f32)>,
}

impl Pane {
    fn index(&self, at: Vec2) -> Option<usize> {
        let inside = at.cmpge(Vec2::ZERO).all() && at.cmplt(self.size).all();
        inside.then(|| at.y as usize * self.size.x as usize + at.x as usize)
    }

    /// The corners freeze first and the oval around the player never does.
    fn onset(&self, at: Vec2) -> f32 {
        let from_middle = ((at / self.size - 0.5) * 2.0).length();
        ((SQRT_2 - from_middle) / (SQRT_2 - CLEAR)).clamp(0.0, CLEAR_FOREVER)
    }

    /// Draws a stem, then a feather of thinner ones at 60 degrees on both sides of it.
    fn grow(&mut self, root: Vec2, stem: Stem, rng: &mut fastrand::Rng) {
        let mut at = root;
        let mut angle = stem.angle;
        let mut joints = Vec::new();
        for step in 0..stem.length as usize {
            let onset = self.onset(at);
            let Some(index) = self.index(at) else { break };
            if onset >= CLEAR_FOREVER || self.ice[index].0 < CLEAR_FOREVER {
                break;
            }
            let reached = (onset - CRYSTALS_FIRST).max(stem.since) + step as f32 * 0.0015;
            let shine = [1.0, 0.62, 0.4][stem.order];
            self.ice[index] = (reached.clamp(0.0, 0.99), shine);
            joints.push((at, angle, reached));
            at += Vec2::from_angle(angle);
            angle += stem.bend;
        }
        if stem.order == 2 {
            return;
        }
        for (step, (at, angle, reached)) in joints.into_iter().enumerate().skip(1).step_by(2) {
            let taper = 1.0 - step as f32 / stem.length;
            for side in [-FRAC_PI_3, FRAC_PI_3] {
                let angle = angle + side;
                if stem.order == 0 && stem.length > 24.0 && rng.f32() < 0.12 {
                    let bough = Stem {
                        angle,
                        bend: -stem.bend,
                        length: stem.length * taper * 0.8,
                        since: reached,
                        order: 0,
                    };
                    self.grow(at + Vec2::from_angle(angle) * SQRT_2, bough, rng);
                    continue;
                }
                let twig = Stem {
                    angle,
                    bend: 0.0,
                    length: stem.length * taper * (0.16 + rng.f32() * 0.16),
                    since: reached,
                    order: stem.order + 1,
                };
                self.grow(at + Vec2::from_angle(angle) * SQRT_2, twig, rng);
            }
        }
    }
}

/// The flat crystal at a place: a number between 0 and 1 of its own, and whether this is its rim.
fn plate(at: Vec2) -> (f32, bool) {
    let cell = at.floor().as_ivec2();
    let (mut nearest, mut second, mut own) = (f32::MAX, f32::MAX, 0.0);
    for x in -1..=1 {
        for y in -1..=1 {
            let cell = cell + IVec2::new(x, y);
            let seed = noise(cell.x, cell.y);
            let middle = cell.as_vec2() + Vec2::new(seed, noise(cell.y, cell.x + 77));
            let away = middle.distance(at);
            if away < nearest {
                (second, nearest, own) = (nearest, away, seed);
            } else {
                second = second.min(away);
            }
        }
    }
    (own, second - nearest < 0.05)
}

struct Stem {
    angle: f32,
    /// Turn at every pixel.
    bend: f32,
    length: f32,
    /// The cold at which it starts to grow.
    since: f32,
    /// 0 for the first stem, 1 and 2 for what branches off.
    order: usize,
}

/// One texel per canvas pixel. Red is how cold it has to be for the ice to reach it, where 0 freezes
/// first and 1 stays clear. Green is how bright the ice is there.
pub fn frost_image(canvas: UVec2) -> Image {
    let size = canvas.as_vec2();
    let mut pane = Pane {
        size,
        ice: vec![(CLEAR_FOREVER, 0.0); (canvas.x * canvas.y) as usize],
    };
    let mut rng = fastrand::Rng::with_seed(14);
    let mut roots: Vec<(Vec2, f32)> = Vec::new();
    for along in (0..2 * (canvas.x + canvas.y)).step_by(EDGE_PER_CRYSTAL) {
        let along = along as f32 + rng.f32() * 6.0;
        let (side, rest) = if along < 2.0 * size.x {
            let far = along >= size.x;
            (
                Vec2::new(along % size.x, if far { size.y - 1.0 } else { 0.0 }),
                0.7,
            )
        } else {
            let along = along - 2.0 * size.x;
            let far = along >= size.y;
            (
                Vec2::new(if far { size.x - 1.0 } else { 0.0 }, along % size.y),
                1.0,
            )
        };
        roots.push((side, (40.0 + rng.f32() * 150.0) * rest));
    }
    rng.mix(&mut roots);
    for (root, length) in roots {
        let stem = Stem {
            angle: (size / 2.0 - root).to_angle() + (rng.f32() - 0.5) * 1.5,
            bend: (rng.f32() - 0.5) * 0.045,
            length,
            since: 0.0,
            order: 0,
        };
        pane.grow(root, stem, &mut rng);
    }

    let mut pixels = Vec::with_capacity(pane.ice.len() * 4);
    for y in 0..canvas.y {
        for x in 0..canvas.x {
            let (mut reached, mut shine) = pane.ice[(y * canvas.x + x) as usize];
            let onset = pane.onset(Vec2::new(x as f32, y as f32));
            if reached == CLEAR_FOREVER && onset < CLEAR_FOREVER {
                let (plate, seam) = plate(Vec2::new(x as f32, y as f32) / PLATE);
                let dither = ((x + y * 2) % 4) as f32 * 0.02;
                reached = onset + plate * 0.3 + dither;
                shine = if seam {
                    0.27
                } else {
                    (plate * 5.0).floor() * 0.06
                };
            }
            pixels.extend([
                (reached.clamp(0.0, 1.0) * 255.0) as u8,
                (shine * 255.0) as u8,
                0,
                255,
            ]);
        }
    }
    image_of(canvas.x, canvas.y, pixels, TextureFormat::Rgba8Unorm)
}
