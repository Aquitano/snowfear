//! Project the area of a live strike on the ground, in either camera.
//! Cover is the same solid geometry used by Ground::is_clear. Update it
//! even during a wind-up. A friend can still get a door shut in time.

use crate::{
    bosses::{
        Omen, Reach,
        signals::{Countdown, Signal},
    },
    expedition::breakables::Released,
    ground::Ground,
    iso::Pos,
    stops::Stop,
};
use bevy::{prelude::*, render::render_resource::ShaderType};

pub(super) type Signals<'w, 's> = (
    Query<
        'w,
        's,
        (
            &'static Pos,
            &'static Omen,
            &'static Signal,
            &'static Countdown,
        ),
    >,
    Query<'w, 's, (&'static Pos, &'static Released)>,
);

// At most six jets of the vessel or its beam, and with them a few rods or
// lanes of the crane. Leave room for the floor marks from broken equipment.
// Hostile strikes always have first claim on the buffer.
const STRIKES: usize = 16;
const WALLS: usize = 96;

#[derive(ShaderType, Debug, Default, Clone, Copy)]
struct Strike {
    /// Origin, inner and outer radius (or half-width and length) in tiles.
    shape: Vec4,
    /// Direction along a lane, style and elapsed fraction.
    trace: Vec4,
}

impl Strike {
    fn new(at: Vec2, hit: &Omen, signal: Signal, duration: f32) -> Self {
        let (axis, inner, outer) = match hit.reach {
            Reach::Circle(far) => (Vec2::ZERO, 0., far),
            Reach::Ring(near, far) => (Vec2::ZERO, near, far),
            Reach::Lane { along, half } => (along.normalize_or_zero(), half, along.length()),
        };
        let style = match signal {
            Signal::Rail => 1.,
            Signal::Wave => 2.,
            Signal::Plunger => 3.,
            Signal::Dive => 4.,
            Signal::Weld => 5.,
            Signal::Steam => 4.,
            Signal::Beam => 16.,
            Signal::Hammer => 17.,
            Signal::Heat => 18.,
        };
        let t = (1. - hit.left / duration).clamp(0., 1.);
        Self {
            shape: at.extend(inner).extend(outer),
            trace: axis.extend(style).extend(t),
        }
    }

    fn equipment(at: Vec2, effect: (Stop, f32, f32)) -> Option<Self> {
        use Stop::*;
        let (stop, radius, age) = effect;
        let style = match stop {
            Village => 6.,
            Lake => 7.,
            Ward => 8.,
            Laboratory => 9.,
            Glasshouse => 10.,
            Halt | Caravan => 11.,
            Pit => 12.,
            DrillCamp => 13.,
            IceShelf => 14.,
            Signals | TowerBlock | Array => 15.,
            _ => return None,
        };
        Some(Self {
            shape: at.extend(0.).extend(radius),
            trace: Vec4::new(0., 0., style, age),
        })
    }

    fn screened(&self) -> bool {
        self.shape.z > 0. || (6. ..17.).contains(&self.trace.z)
    }

    /// Reject walls too far away to block any part of the strike.
    /// Include the safe centre of a ring, as it can contain cover too.
    fn reaches(&self, wall: Rect) -> bool {
        let at = self.shape.xy();
        let way = self.trace.xy();
        if way == Vec2::ZERO {
            return self.screened()
                && at.distance_squared(at.clamp(wall.min, wall.max)) <= self.shape.w.powi(2);
        }
        let side = way.perp();
        // Test the wall's axes as well as the rail's. A long train wall
        // can span both projections from the other side of the district.
        let end = at + way * self.shape.w;
        let width = side.abs() * self.shape.z;
        if wall.max.cmplt(at.min(end) - width).any() || wall.min.cmpgt(at.max(end) + width).any() {
            return false;
        }
        let offset = wall.center() - at;
        let extent = wall.half_size();
        let along = offset.dot(way);
        let extra = extent.dot(way.abs());
        along >= -extra
            && along <= self.shape.w + extra
            && offset.dot(side).abs() <= self.shape.z + extent.dot(side.abs())
    }
}

#[derive(ShaderType, Debug, Clone)]
pub(super) struct Floor {
    counts: Vec4,
    strikes: [Strike; STRIKES],
    walls: [Vec4; WALLS],
}

impl Default for Floor {
    fn default() -> Self {
        Self {
            counts: Vec4::ZERO,
            strikes: [Strike::default(); STRIKES],
            walls: [Vec4::ZERO; WALLS],
        }
    }
}

impl Floor {
    pub fn gather(&mut self, ground: &Ground, (signals, equipment): Signals) {
        self.counts = Vec4::ZERO;
        for (i, (pos, hit, signal, duration)) in signals.iter().take(STRIKES).enumerate() {
            self.strikes[i] = Strike::new(pos.tile, hit, *signal, duration.0);
            self.counts.x += 1.;
        }
        let start = self.counts.x as usize;
        let marks = equipment
            .iter()
            .filter_map(|(pos, wave)| Strike::equipment(pos.tile, wave.footprint()));
        for (slot, mark) in self.strikes[start..].iter_mut().zip(marks) {
            *slot = mark;
            self.counts.x += 1.;
        }
        let strikes = &self.strikes[..self.counts.x as usize];
        if strikes.iter().any(Strike::screened) {
            self.counts.y = blockers(ground, strikes, &mut self.walls) as f32;
        }
    }
}

fn blockers(ground: &Ground, strikes: &[Strike], walls: &mut [Vec4]) -> usize {
    let nearby = |wall: &Rect| strikes.iter().any(|strike| strike.reaches(*wall));
    let mut count = 0;
    for wall in ground.hull().filter(nearby) {
        walls[count] = Vec4::new(wall.min.x, wall.min.y, wall.max.x, wall.max.y);
        count += 1;
    }
    // A row of tiles can cast one shadow. Keep both ends aligned with
    // the hit boxes, including on the far side of the open blast doors.
    let mut cells: Vec<_> = ground
        .cover
        .iter()
        .copied()
        .filter(|cell| {
            let corner = cell.as_vec2();
            nearby(&Rect::from_corners(corner, corner + 1.))
        })
        .collect();
    cells.sort_unstable_by_key(|cell| (cell.y, cell.x));
    let mut previous = None;
    for cell in cells {
        if previous == Some(cell - IVec2::X) {
            walls[count - 1].z += 1.;
        } else if count < walls.len() {
            let at = cell.as_vec2();
            walls[count] = Vec4::new(at.x, at.y, at.x + 1., at.y + 1.);
            count += 1;
        } else {
            // Err towards showing danger if a future map outgrows the buffer.
            break;
        }
        previous = Some(cell);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warn(at: Vec2, reach: Reach, kind: Signal) -> Strike {
        Strike::new(
            at,
            &Omen {
                reach,
                left: 0.25,
                damage: 1.,
                push: 0.,
            },
            kind,
            1.,
        )
    }

    #[test]
    fn closing_a_door_blocks_a_rail_but_not_a_falling_rod() {
        let mut ground = Ground::default();
        let at = Vec2::new(15.5, 10.5);
        let rail = warn(
            at,
            Reach::Lane {
                along: Vec2::new(4., 3.),
                half: 0.85,
            },
            Signal::Rail,
        );
        assert_eq!(rail.shape, Vec4::new(15.5, 10.5, 0.85, 5.));
        assert_eq!(rail.trace, Vec4::new(0.8, 0.6, 1., 0.75));
        let to = Vec2::new(19.5, 13.5);
        let mut walls = [Vec4::ZERO; WALLS];
        ground.cover.insert(IVec2::new(13, 9));
        ground.cover.insert(IVec2::new(17, 7));
        assert!(ground.is_clear(at, to));
        assert_eq!(blockers(&ground, &[rail], &mut walls), 0);
        ground.cover.extend((16..=18).map(|x| IVec2::new(x, 12)));
        assert!(!ground.is_clear(at, to));
        assert_eq!(blockers(&ground, &[rail], &mut walls), 1);
        assert_eq!(walls[0], Vec4::new(16., 12., 19., 13.));
        let rod = warn(to, Reach::Circle(1.7), Signal::Plunger);
        assert_eq!(blockers(&ground, &[rod], &mut walls), 0);
    }

    #[test]
    fn a_wall_cuts_off_the_spilled_net_even_though_its_centre_is_filled() {
        let at = Vec2::new(11.5, 15.5);
        let net = Strike::equipment(at, (Stop::Lake, 2.85, 0.5)).unwrap();
        assert_eq!(net.shape, Vec4::new(11.5, 15.5, 0., 2.85));
        assert_eq!(net.trace, Vec4::new(0., 0., 7., 0.5));
        let mut ground = Ground::default();
        ground.cover.extend([IVec2::new(10, 14), IVec2::new(7, 15)]);
        let mut walls = [Vec4::ZERO; WALLS];
        assert_eq!(blockers(&ground, &[net], &mut walls), 1);
        assert_eq!(walls[0], Vec4::new(10., 14., 11., 15.));
    }

    #[test]
    fn a_tank_in_the_safe_centre_still_shields_the_outer_ring() {
        let mut ground = Ground::default();
        let at = Vec2::new(16.5, 2.5);
        let steam = warn(at, Reach::Ring(4.2, 6.6), Signal::Wave);
        let mut walls = [Vec4::ZERO; WALLS];
        ground.cover.extend([
            IVec2::new(17, 2),
            IVec2::new(18, 2),
            IVec2::new(23, 3),
            IVec2::new(24, 2),
        ]);
        assert_eq!(blockers(&ground, &[steam], &mut walls), 2);
        assert_eq!(walls[0], Vec4::new(17., 2., 19., 3.));
        assert_eq!(walls[1], Vec4::new(23., 3., 24., 4.));
    }
}
