//! The tracks between the places, and the way from one to another.

use std::sync::LazyLock;

use bevy::prelude::*;

use super::{COLUMNS, Lane, PLANT, Place, places_of, spot_of};
use crate::stops::{Land, Stop};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Node {
    /// Where the line comes onto the table.
    Edge,
    /// Where the two tracks of a column of lands part, and where they meet again.
    Parts(usize),
    Meets(usize),
    At(Stop),
}

/// A piece of track without a switch in it.
pub struct Track {
    pub from: Node,
    pub to: Node,
    /// Places about half a pixel apart, and how far each of them is from the first one.
    pub points: Vec<(Vec2, f32)>,
}

impl Track {
    pub fn length(&self) -> f32 {
        self.points.last().map_or(0.0, |last| last.1)
    }
}

/// A track that a train takes, and whether it runs along it from its first end.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Leg {
    pub track: usize,
    pub forward: bool,
}

pub struct Line {
    pub tracks: Vec<Track>,
}

pub static LINE: LazyLock<Line> = LazyLock::new(Line::lay);

/// How far it is between two places, with the table seen from the side.
pub fn far(a: Vec2, b: Vec2) -> f32 {
    ((b - a) * Vec2::new(1.0, 2.0)).length()
}

/// The points along a curve through all of these.
fn curve(knots: &[Vec2]) -> Vec<Vec2> {
    let last = knots.len() - 1;
    let before = knots[0] * 2.0 - knots[1];
    let after = knots[last] * 2.0 - knots[last - 1];
    let knot = |index: i32| match index {
        ..0 => before,
        index if index as usize > last => after,
        index => knots[index as usize],
    };
    let mut points = Vec::new();
    for index in 0..last as i32 {
        let [a, b, c, d] = [-1, 0, 1, 2].map(|step| knot(index + step));
        let steps = ((far(b, c) * 2.0) as i32).max(2);
        points.extend((0..steps).map(|step| {
            let t = step as f32 / steps as f32;
            0.5 * (2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        }));
    }
    points.push(knots[last]);
    points
}

impl Line {
    fn lay() -> Self {
        let mut line = Self { tracks: Vec::new() };
        let parts = |column: usize| {
            let aside = if column == 0 { 18 } else { 12 };
            let row = [199, 203, 192][column];
            (
                Some(Node::Parts(column)),
                IVec2::new(COLUMNS[column] + aside, row),
            )
        };
        let meets = |column: usize| {
            let row = [202, 191, 195][column];
            (
                Some(Node::Meets(column)),
                IVec2::new(COLUMNS[column + 1] - 12, row),
            )
        };
        let edge = (Some(Node::Edge), IVec2::new(COLUMNS[0], 204));
        line.cut(&[edge, parts(0)]);
        for land in Land::ALL {
            let (column, is_in_front) = spot_of(land);
            let from = |x: i32, back: i32, front: i32| {
                let row = if is_in_front { front } else { back };
                (None, IVec2::new(COLUMNS[column] + x, row))
            };
            let to = |x: i32, back: i32, front: i32| {
                let row = if is_in_front { front } else { back };
                (None, IVec2::new(COLUMNS[column + 1] - x, row))
            };
            let knot = |place: &Place| {
                let at = place.at + IVec2::X * COLUMNS[column];
                (Some(Node::At(place.stop)), at)
            };
            let on = |lane: Lane| {
                let places = places_of(land).filter(move |it| it.lane == lane);
                places.map(knot).collect::<Vec<_>>()
            };
            let begins: Vec<_> = [
                (None, parts(column).1 - IVec2::X * 26),
                parts(column),
                from(30, 178, 217),
            ]
            .into_iter()
            .chain(on(Lane::Both))
            .collect();
            let outer = on(Lane::Outer);
            let mut way = begins.clone();
            way.extend(&outer);
            way.extend([to(58, 150, 243), to(28, 180, 214), meets(column)]);
            line.cut(&way);
            let mut way = begins;
            way.extend(on(Lane::Inner));
            way.extend([to(38, 184, 209), meets(column)]);
            line.cut(&way);
            for siding in on(Lane::Siding) {
                let last = *outer.last().expect("each land has one there");
                let bend = (
                    None,
                    siding.1 + IVec2::new(-40, if is_in_front { 1 } else { 4 }),
                );
                line.cut(&[last, bend, siding]);
            }
            for corner in on(Lane::Corner) {
                let bend = from(17, 168, 230);
                let turn = from(18, 144, 252);
                line.cut(&[parts(column), bend, turn, corner]);
            }
        }
        for column in 0..COLUMNS.len() - 2 {
            let before = (None, meets(column).1 - IVec2::new(28, 2));
            let after = (None, parts(column + 1).1 + IVec2::X * 18);
            line.cut(&[before, meets(column), parts(column + 1), after]);
        }
        let last = COLUMNS.len() - 2;
        let to_the_gate = [
            (None, IVec2::new(COLUMNS[last + 1] - 40, 188)),
            meets(last),
            (None, IVec2::new(COLUMNS[last + 1] + 14, 193)),
            (None, PLANT - IVec2::new(43, 3)),
            (None, PLANT - IVec2::new(20, -2)),
            (Some(Node::At(Stop::Station)), PLANT),
            (None, PLANT + IVec2::new(14, -7)),
        ];
        line.cut(&to_the_gate);
        line
    }

    /// Lays a curve through all of these and keeps the pieces between those with a name.
    fn cut(&mut self, knots: &[(Option<Node>, IVec2)]) {
        let points = curve(&knots.iter().map(|(_, at)| at.as_vec2()).collect::<Vec<_>>());
        let named = knots
            .iter()
            .filter_map(|(node, at)| Some((((*node)?), at.as_vec2())));
        let named: Vec<(Node, usize)> = named
            .map(|(node, at)| {
                let nearest = (0..points.len())
                    .min_by(|a, b| {
                        let away = |index: usize| points[index].distance_squared(at);
                        away(*a).total_cmp(&away(*b))
                    })
                    .unwrap_or_default();
                (node, nearest)
            })
            .collect();
        for &[(from, first), (to, last)] in named.array_windows::<2>() {
            let is_there = self.tracks.iter().any(|it| (it.from, it.to) == (from, to));
            if is_there || last <= first {
                continue;
            }
            let mut length = 0.0;
            let mut before = points[first];
            let points = points[first..=last].iter().map(|at| {
                length += far(before, *at);
                before = *at;
                (*at, length)
            });
            self.tracks.push(Track {
                from,
                to,
                points: points.collect(),
            });
        }
    }

    /// The shortest way along the tracks. Nothing if one is there already.
    pub fn way(&self, from: Node, to: Node) -> Vec<Leg> {
        // How far each end is, and over which track one gets there.
        let mut known: Vec<(Node, f32, Option<Leg>)> = vec![(from, 0.0, None)];
        let mut done = 0;
        while done < known.len() {
            let nearest = (done..known.len())
                .min_by(|a, b| known[*a].1.total_cmp(&known[*b].1))
                .unwrap_or(done);
            known.swap(done, nearest);
            let (here, so_far, _) = known[done];
            done += 1;
            if here == to {
                break;
            }
            for (index, track) in self.tracks.iter().enumerate() {
                let (forward, there) = match here {
                    here if here == track.from => (true, track.to),
                    here if here == track.to => (false, track.from),
                    _ => continue,
                };
                let far = so_far + track.length();
                let leg = Some(Leg {
                    track: index,
                    forward,
                });
                match known.iter_mut().find(|(node, ..)| *node == there) {
                    Some(old) if old.1 > far => (old.1, old.2) = (far, leg),
                    Some(_) => {}
                    None => known.push((there, far, leg)),
                }
            }
        }
        let mut legs = Vec::new();
        let mut here = to;
        while let Some((.., Some(leg))) = known.iter().find(|(node, ..)| *node == here) {
            legs.push(*leg);
            let track = &self.tracks[leg.track];
            here = if leg.forward { track.from } else { track.to };
        }
        legs.reverse();
        legs
    }
}
