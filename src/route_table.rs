//! The model of the country on the route table: where each place lies on it, which tracks lead there and
//! which key points at it. The rules ask it too, so in here nothing knows the window, the clock or a
//! random number.

mod light;
mod paint;
mod show;
mod tracks;
mod train;

use bevy::prelude::*;

use crate::stops::{Land, Stop};

pub use paint::{BACK, FRONT, GAP, RIGHT};
#[cfg(test)]
pub use show::set_up;
#[cfg(all(test, feature = "measure"))]
pub use show::zoom_out;
pub use show::{
    Look, ShownTable, TablePlugin, Tint, figures, is_in_front, roll_on, signal_at, tint_of,
};

/// The track on which a place lies. Two of them go through each land, one along the edge of the table and
/// one near its middle, and the sidings to the bosses end there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lane {
    /// Where the two part.
    Both,
    Outer,
    Inner,
    /// Goes off behind the last place on the outer track.
    Siding,
    /// Goes off before the first place.
    Corner,
}

/// Column and row of the table, both in pixels. A row further down is nearer to the viewer.
pub struct Place {
    pub stop: Stop,
    pub lane: Lane,
    pub at: IVec2,
}

const fn place(stop: Stop, lane: Lane, x: i32, y: i32) -> Place {
    Place {
        stop,
        lane,
        at: IVec2::new(x, y),
    }
}

/// Every place, counted from the left edge of its land. A new stop is one line here and its model in
/// `paint::models`. Places on one track stand in the order from left to right.
const PLACES: [Place; 29] = {
    use Lane::*;
    [
        place(Stop::Timber, Both, 82, 162),
        place(Stop::Glasshouse, Outer, 134, 142),
        place(Stop::Lake, Inner, 172, 174),
        place(Stop::Village, Outer, 212, 141),
        place(Stop::Sawmill, Siding, 272, 127),
        place(Stop::Breakwater, Corner, 34, 128),
        place(Stop::Halt, Both, 82, 234),
        place(Stop::Yard, Outer, 128, 259),
        place(Stop::ColdStore, Inner, 164, 224),
        place(Stop::Signals, Outer, 202, 260),
        place(Stop::Pit, Inner, 240, 223),
        place(Stop::Foundry, Siding, 276, 268),
        place(Stop::Flooded, Corner, 32, 266),
        place(Stop::Boulevard, Both, 62, 161),
        place(Stop::TowerBlock, Outer, 136, 141),
        place(Stop::Parking, Inner, 172, 173),
        place(Stop::Skyline, Siding, 246, 127),
        place(Stop::Post, Both, 62, 234),
        place(Stop::Express, Outer, 124, 259),
        place(Stop::Camp, Inner, 172, 224),
        place(Stop::Observatory, Siding, 248, 268),
        place(Stop::Caravan, Both, 66, 160),
        place(Stop::DrillCamp, Outer, 134, 141),
        place(Stop::IceShelf, Inner, 176, 173),
        place(Stop::Crevasse, Siding, 246, 127),
        place(Stop::Laboratory, Both, 62, 234),
        place(Stop::Array, Outer, 122, 259),
        place(Stop::Ward, Inner, 172, 224),
        place(Stop::Vault, Siding, 248, 268),
    ]
};

/// Where the columns of lands begin, and where the last one ends.
pub const COLUMNS: [i32; 4] = [108, 428, 718, 1008];
/// Two lands lie behind each other, and this row is the border.
pub const BORDER: i32 = 197;
/// The nuclear facility stands on a piece of the table of its own.
const PLANT: IVec2 = IVec2::new(1094, 197);

/// The column of a land, and whether it lies in front.
pub fn spot_of(land: Land) -> (usize, bool) {
    match land {
        Land::Woods => (0, false),
        Land::Works => (0, true),
        Land::City => (1, false),
        Land::Waste => (1, true),
        Land::Ice => (2, false),
        Land::Institute => (2, true),
    }
}

/// Where a place lies on the table.
pub fn at(stop: Stop) -> IVec2 {
    let found = PLACES.iter().find(|place| place.stop == stop);
    found.map_or(PLANT, |place| {
        place.at + IVec2::X * COLUMNS[spot_of(stop.land()).0]
    })
}

pub fn places_of(land: Land) -> impl Iterator<Item = &'static Place> {
    PLACES.iter().filter(move |place| place.stop.land() == land)
}

/// Where a direction key points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Up,
    Left,
    Down,
    Right,
}

impl Way {
    pub const ALL: [Way; 4] = [Way::Up, Way::Left, Way::Down, Way::Right];

    /// What the menu cursor would do: down and to the right.
    pub fn of(step: i32, turn: i32) -> Option<Self> {
        match (step.signum(), turn.signum()) {
            (-1, _) => Some(Way::Up),
            (1, _) => Some(Way::Down),
            (_, -1) => Some(Way::Left),
            (_, 1) => Some(Way::Right),
            _ => None,
        }
    }

    /// How far aside from this direction a place lies, in hundredths of the way to it.
    pub fn strays(self, from: Stop, to: Stop) -> i32 {
        let (along, aside) = self.measure(from, to);
        if along > 0 {
            aside * 100 / along
        } else {
            i32::MAX
        }
    }

    /// How far a place lies in this direction and how far beside it. The table is seen from the side, so
    /// a row counts for more than a column.
    fn measure(self, from: Stop, to: Stop) -> (i32, i32) {
        let away = (at(to) - at(from)) * IVec2::new(10, 17);
        match self {
            Way::Up => (-away.y, away.x.abs()),
            Way::Down => (away.y, away.x.abs()),
            Way::Left => (-away.x, away.y.abs()),
            Way::Right => (away.x, away.y.abs()),
        }
    }
}

/// The nearest place that a key points at from another one, by its number in the list. A key without one
/// takes a place that lies far aside, as long as no other key leads there. So all of them can be reached.
pub fn next(offered: &[Stop], here: usize, way: Way) -> Option<usize> {
    let others = |way: Way| {
        let from = offered[here];
        let all = offered
            .iter()
            .enumerate()
            .filter(move |(index, _)| *index != here);
        all.map(move |(index, to)| (index, way.measure(from, *to)))
            .filter(|(_, (along, _))| *along > 0)
    };
    let straight = |way: Way| {
        others(way)
            .filter(|(_, (along, aside))| aside * 4 <= along * 9)
            .min_by_key(|(_, (along, aside))| along + aside * 2)
            .map(|(index, _)| index)
    };
    straight(way).or_else(|| {
        others(way)
            .filter(|(index, _)| {
                Way::ALL
                    .iter()
                    .all(|other| straight(*other) != Some(*index))
            })
            .min_by_key(|(_, (along, aside))| aside * 100 / along)
            .map(|(index, _)| index)
    })
}

#[cfg(test)]
mod tests {
    use super::{
        tracks::{LINE, Node},
        *,
    };

    /// Every handful of ways that `Run::deal_forks` can lay out, and some more.
    fn offers() -> impl Iterator<Item = Vec<Stop>> {
        let roads = || Stop::ROUTE.into_iter().filter(|it| *it != Stop::Station);
        let pairs = roads().flat_map(move |a| roads().map(move |b| [a, b]));
        let pairs = pairs.filter(|[a, b]| a != b);
        let bosses = || Stop::ALL.into_iter().filter(|stop| stop.is_siding());
        pairs.flat_map(move |[a, b]| {
            let with_a_boss = bosses().map(move |boss| vec![a, b, boss]);
            let ways = with_a_boss.chain([vec![a, b]]);
            ways.flat_map(|ways| {
                let mut all = ways.clone();
                all.insert(2, Stop::Station);
                [ways, all]
            })
        })
    }

    #[test]
    fn every_place_has_a_spot_of_its_own_in_its_land() {
        for stop in Stop::ALL {
            let here = at(stop);
            let others = Stop::ALL.into_iter().filter(|other| *other != stop);
            for other in others {
                let away = (at(other) - here).abs();
                assert!(away.x >= 30 || away.y >= 30, "{stop:?} and {other:?}");
            }
            assert_eq!(
                PLACES.iter().filter(|it| it.stop == stop).count(),
                usize::from(stop != Stop::Station),
                "{stop:?}"
            );
        }
    }

    #[test]
    fn the_direction_keys_reach_every_way_and_never_go_astray() {
        for offered in offers() {
            for from in 0..offered.len() {
                let mut reached = vec![from];
                let mut looked = 0;
                while let Some(&here) = reached.get(looked) {
                    looked += 1;
                    for way in Way::ALL {
                        let Some(to) = next(&offered, here, way) else {
                            continue;
                        };
                        let away = at(offered[to]) - at(offered[here]);
                        let is_there = match way {
                            Way::Up => away.y < 0,
                            Way::Down => away.y > 0,
                            Way::Left => away.x < 0,
                            Way::Right => away.x > 0,
                        };
                        assert!(is_there, "{way:?} in {offered:?} from {here}");
                        if !reached.contains(&to) {
                            reached.push(to);
                        }
                    }
                }
                assert_eq!(reached.len(), offered.len(), "from {from} in {offered:?}");
            }
        }
    }

    #[test]
    fn a_track_leads_from_every_place_to_every_other() {
        for from in Stop::ALL {
            for to in Stop::ALL {
                let legs = LINE.way(Node::At(from), Node::At(to));
                assert_eq!(legs.is_empty(), from == to, "{from:?} to {to:?}");
            }
        }
    }
}
