//! The train on the table. It runs along the tracks, ahead where the engine looks and backwards where it
//! does not, like a real one that has to change its direction at a switch.

use bevy::prelude::*;

use super::tracks::{LINE, Leg, Node, far};

/// From the front of the engine to the end of the last coach.
const LONG: f32 = 46.0;
/// Pixels it goes in a second, and the least and the most time that a ride takes.
const PACE: f32 = 330.0;
const TAKES: [f32; 2] = [1.1, 2.2];

/// Places on the table, each with how far it is from the first one.
type Path = Vec<(Vec2, f32)>;

/// A part of a ride without a change of direction.
struct Run {
    path: Path,
    from: f32,
    to: f32,
}

#[derive(Default)]
pub struct Train {
    path: Path,
    head: f32,
    ahead: Vec<Run>,
    /// How far the ride goes in all, how far it has come, and its seconds.
    ride: Option<(f32, f32, f32)>,
    pub speed: f32,
}

fn measured(points: impl IntoIterator<Item = Vec2>) -> Path {
    let mut path: Path = Vec::new();
    for point in points {
        let so_far = path
            .last()
            .map_or(0.0, |(last, so_far)| so_far + far(*last, point));
        path.push((point, so_far));
    }
    path
}

fn end(path: &Path) -> f32 {
    path.last().map_or(0.0, |last| last.1)
}

/// The place so far along a path, and which way it leads there.
fn spot(path: &Path, along: f32) -> (Vec2, Vec2) {
    let after = path.partition_point(|(_, far)| *far <= along);
    let after = after.clamp(1, path.len().max(2) - 1);
    let (Some(&(a, from)), Some(&(b, to))) = (path.get(after - 1), path.get(after)) else {
        return default();
    };
    let share = if to > from {
        ((along - from) / (to - from)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a.lerp(b, share), b - a)
}

/// The last stretch before a place on a path.
fn tail(path: &Path, at: f32) -> Vec<Vec2> {
    let long = LONG + 20.0;
    let on_it = path.iter().filter(|(_, far)| (at - long..at).contains(far));
    on_it
        .map(|(point, _)| *point)
        .chain([spot(path, at).0])
        .collect()
}

fn points(leg: Leg) -> Vec<Vec2> {
    let track = LINE.tracks[leg.track].points.iter().map(|(at, _)| *at);
    match leg.forward {
        true => track.collect(),
        false => track.rev().collect(),
    }
}

/// Which way a line of points begins.
fn begins(points: &[Vec2]) -> Vec2 {
    let ahead = points.len().saturating_sub(1).min(10);
    (points[ahead] - points[0]) * Vec2::new(1.0, 2.0)
}

/// Goes on where a line of points ends, so that there is room for the rest of the train.
fn beyond(points: &[Vec2]) -> Vec<Vec2> {
    let last = points[points.len() - 1];
    let back: Vec<Vec2> = points.iter().rev().take(11).copied().collect();
    let way = -begins(&back).normalize_or(Vec2::X);
    let on =
        LINE.tracks.iter().enumerate().flat_map(|(track, _)| {
            [true, false].map(|forward| self::points(Leg { track, forward }))
        });
    let on = on
        .filter(|next| next[0].distance(last) < 3.0)
        .map(|next| (begins(&next).normalize_or_zero().dot(way), next))
        .filter(|(same, _)| *same > 0.55)
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let room = LONG + 24.0;
    let mut path = measured(
        [last]
            .into_iter()
            .chain(on.into_iter().flat_map(|(_, next)| next)),
    );
    path.retain(|(_, far)| *far <= room);
    let lacks = room - end(&path);
    let mut points: Vec<Vec2> = path.into_iter().map(|(at, _)| at).skip(1).collect();
    let from = points.last().copied().unwrap_or(last);
    points.push(from + way * Vec2::new(1.0, 0.5) * lacks.max(1.0));
    points
}

impl Train {
    /// Stands at a place, as if it had come from another one.
    pub fn at(here: Node, from: Node) -> Self {
        let way = |from: Node| -> Vec<Vec2> {
            LINE.way(from, here).into_iter().flat_map(points).collect()
        };
        let mut line = way(from);
        if end(&measured(line.iter().copied())) < LONG + 20.0 {
            line = way(Node::Edge);
        }
        if let Some(first) = line.first().copied() {
            line.insert(0, first - Vec2::new(70.0, -1.0));
        }
        let path = measured(line);
        Self {
            head: end(&path),
            path,
            ..default()
        }
    }

    /// Sets off to another place.
    pub fn depart(&mut self, here: Node, to: Node) {
        let mut parts: Vec<(bool, Vec<Vec2>)> = Vec::new();
        let (_, looks) = spot(&self.path, self.head);
        for leg in LINE.way(here, to) {
            let next = points(leg);
            let way = begins(&next);
            match parts.last_mut() {
                None => parts.push(((looks * Vec2::new(1.0, 2.0)).dot(way) >= 0.0, next)),
                Some((is_ahead, last)) => {
                    let back: Vec<Vec2> = last.iter().rev().take(11).copied().collect();
                    match begins(&back).dot(way) > 0.0 {
                        // It would have to turn on the spot, so it runs the other way from here on.
                        true => {
                            let is_ahead = !*is_ahead;
                            parts.push((is_ahead, next));
                        }
                        false => last.extend(next),
                    }
                }
            }
        }
        let mut behind = tail(&self.path, self.head);
        for (is_ahead, line) in parts {
            let run = if is_ahead {
                let from = end(&measured(behind.iter().copied()));
                let path = measured(behind.iter().copied().chain(line));
                Run {
                    from,
                    to: end(&path),
                    path,
                }
            } else {
                // The front of the engine stops where the place is, and the coaches have gone beyond it.
                let mut whole = beyond(&line);
                whole.reverse();
                let to = end(&measured(whole.iter().copied().chain(line.last().copied())));
                whole.extend(line.iter().rev());
                let path = measured(whole);
                Run {
                    from: end(&path),
                    to,
                    path,
                }
            };
            behind = tail(&run.path, run.to);
            self.ahead.push(run);
        }
        let whole: f32 = self.ahead.iter().map(|run| (run.to - run.from).abs()).sum();
        if whole > 0.0 {
            self.ride = Some((whole, 0.0, 0.0));
        }
    }

    pub fn is_riding(&self) -> bool {
        self.ride.is_some()
    }

    pub fn go_on(&mut self, dt: f32) {
        let Some((whole, before, seconds)) = &mut self.ride else {
            self.speed *= (-dt * 3.0).exp();
            return;
        };
        *seconds += dt;
        let takes = (*whole / PACE).clamp(TAKES[0], TAKES[1]);
        let share = (*seconds / takes).min(1.0);
        let gone = share * share * (3.0 - 2.0 * share) * *whole;
        self.speed = (gone - *before) / dt.max(0.001);
        *before = gone;
        let mut left = gone;
        for run in &self.ahead {
            let long = (run.to - run.from).abs();
            if left <= long || std::ptr::eq(run, &self.ahead[self.ahead.len() - 1]) {
                self.path.clone_from(&run.path);
                self.head = run.from + (run.to - run.from).signum() * left.min(long);
                break;
            }
            left -= long;
        }
        if share >= 1.0 {
            self.ride = None;
            self.ahead.clear();
        }
    }

    /// Where the engine and the coaches are, and which way they look.
    pub fn cars(&self) -> [(Vec2, Vec2); 3] {
        [9.0, 28.0, 46.0].map(|back| spot(&self.path, self.head - back))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stops::Stop;

    #[test]
    fn the_train_gets_to_every_place_without_a_jump() {
        for from in Stop::ALL {
            for to in Stop::ALL.into_iter().filter(|to| *to != from) {
                let mut train = Train::at(Node::At(from), Node::Edge);
                train.depart(Node::At(from), Node::At(to));
                let mut before = train.cars()[0].0;
                let mut most = 0.0_f32;
                while train.is_riding() {
                    train.go_on(1.0 / 60.0);
                    let here = train.cars()[0].0;
                    most = most.max(far(before, here));
                    before = here;
                }
                let place = super::super::at(to).as_vec2();
                assert!(
                    before.distance(place) < 14.0,
                    "{from:?} to {to:?} at {before}"
                );
                assert!(most < 40.0, "{from:?} to {to:?} jumps by {most}");
            }
        }
    }
}
