//! The city. Streets between towers that nobody has entered for years. Everything in here goes by its ears,
//! so each place has a way around that makes no noise, and jammed doors that make it shorter for whoever
//! wants to be heard. The signs are those of the maps in `stops`.

use crate::art::{
    Look,
    palette::{COAL, LINING, PALE, RED, STONE},
    raster::{noise, tone},
};

use super::Stop;

/// A street between two rows of shops, with a tram dead across the middle of it. The doors to the street are
/// jammed. Those to the alley behind the right row and to the yard on the left are open.
pub(super) const BOULEVARD: &str = "\
==  #######   ,,,,,,  #######
==  #l..s.#   ,,m,,,  #c..l.#
==  #.....J   ,,,,,,  J....b#
==  #b....# j ,,,,,,  #.n...#
==  ##.####   ,,,,,,  ###.###
==            ,,,,,,  #w...s#
==L           ,,,,,,  #......
==     s      ,,t,,,  #b...l#
==            ,,,,,,  #######
==            ,,,,,,  #....c#
==  b         ,,,,,,  J.s....
==,,,,,,,,,,,,,,,,,,  #.b...#
==,,,,,,,,,,,,,,,,,,  ###.###
==,,,,,,,,,,,,,,,,,,  #l....#
==            ,,,,,,  #..n..#
==  s    m    ,,,,,,  #..K..#
==          j ,,,,,,  #######
==L           ,,,,,,
==            ,,,,,,,,,,,,,,,
==  ##.####   ,,,,,,  #######
==  #....b#   ,,,U,,  #s..c.#
==  #.n...J   ,,,,,,  J..n...
==  #l..w.#   ,,,,,,  #.l..b#
==  #######   ,,,,,,  #######
==        d        d          o";

/// The lobby has lost its front. Behind it the flats lie around the shafts of the lifts, and the long
/// corridor leads past all of them.
pub(super) const TOWER_BLOCK: &str = "\
==    ######################
==    #l..s#...b#..n.#c...l#
==    #....#..n.#....J.....#
==    #b...J....#.s..#.....#
==    ##.#####.####.####.###
==    #........#...........#
==L   #...I..I.J...........#
==    #........#..######...#
==    #........#..#l..b#..##
==    ............J....#...#
==    ............#.n..#...#
==,,,,....I..I....##.###..n#
==,,,,....................s#
==,,,,....I..I....##.###..##
==    ............#....#...#
==    #........#..#s.c.J...#
==    #........#..#..l.#.b.#
==    #...I..I.J..######...#
==    #........#...........#
==    ##.#####.####.####.###
==    #....#....#....#.....#
==    #.c..J..b.#.n..J..K..#
==    #l...#s...#..w.#....l#
==    ######################
==  m             m      d";

/// Every wreck is worth a lot of scrap, and taking one apart is heard across the whole deck. The pillars and
/// the cars are all there is to hide behind. The keepsake is in the room at the far end, behind a jammed door.
pub(super) const PARKING: &str = "\
==  #######################
==  #l.b#.................#
==  #...J..W...W...W...W..#
==  #.n.#.................#
==  #...#................s#
==  ##.##....I......I.....#
==  #.....................#
==  #.......n.....n.......#
==L ......................#
==  ..........W...W...W...#
==,,,,....................#
==,,,,,,..................#
==,,,,,,..................#
==,,,,....................#
==  ......I......I........#
==  #.................n...#
==  #....W.....W......#J###
==  #.................#..s#
==  #.................#.c.#
==  #...n.......n.....#..K#
==  #b...........w....#l..#
==  #######################
==       m              p";

/// The square in front of the tallest tower. A dead tram, a bus, a truck and the pillars of the old gate
/// break every long line across it, and one gets around each of them on both sides.
pub(super) const SKYLINE: &str = "\
==  o     ##############  d
==        #l...I..I..c.#
==        #............#
==        #.s.........K#
==        ####......####  o
==
==L   I      ,,,,  I
==           ,,,,
==   s       ,,,,     U
==           ,,,,
==,,,,,,,,,,,,,,,,,,,,,
==,,,,,,,,,,,,,,,,,,,,,,,,,,
==,,,,,,,,,,,,@,,,,,,,,,,,,,
==,,,,,,,,,,,,,,,,,,,,,,,,,,
==           ,,,,
==           ,,,,      I
==           ,,,,
==  b        ,,,,  W
==       t   ,,,,
==           ,,,,       s
==L   m      ,,,,   I
==                     m
==    w              c
==  d        p     m      o
==";

/// What stands beyond the edges of a map. The towers behind it hide nobody. Those in front of it stand so
/// far away that only their roofs come up from below, at the edge of the ground.
pub(super) fn backdrop(stop: Stop) -> &'static [(Look, f32, f32)] {
    match stop {
        Stop::Boulevard => &[
            (Look::Skyscraper(2), 11.0, -9.2),
            (Look::TrafficLight, 17.6, -6.6),
            (Look::Skyscraper(0), 27.5, -9.4),
            (Look::Skyscraper(1), 35.0, -9.0),
            (Look::StreetHouse(0), 43.4, 1.0),
            (Look::StreetHouse(1), 42.0, 9.0),
            (Look::Skyscraper(0), 53.4, 20.0),
            (Look::Skyscraper(3), 53.0, 33.0),
            (Look::Bus, 20.6, 25.4),
            (Look::Skyscraper(1), 40.0, 40.4),
            (Look::Skyscraper(2), 27.0, 39.4),
        ],
        Stop::Parking => &[
            (Look::Skyscraper(3), 11.5, -9.4),
            (Look::Skyscraper(1), 21.0, -9.0),
            (Look::Skyscraper(0), 29.5, -9.4),
            (Look::StreetLamp, 16.0, -6.6),
            (Look::StreetHouse(1), 40.4, 3.0),
            (Look::Bus, 35.6, 12.0),
            (Look::Skyscraper(2), 50.4, 22.0),
            (Look::Skyscraper(1), 40.0, 39.4),
            (Look::Skyscraper(3), 27.0, 39.4),
        ],
        Stop::TowerBlock => &[
            (Look::Skyscraper(1), 13.5, -9.0),
            (Look::Skyscraper(0), 19.0, -9.4),
            (Look::Skyscraper(2), 25.5, -9.2),
            (Look::StreetLamp, 9.0, -6.6),
            (Look::StreetHouse(0), 40.2, 6.0),
            (Look::Tram, 36.4, 17.0),
            (Look::Skyscraper(3), 50.0, 20.0),
            (Look::Skyscraper(2), 41.0, 39.4),
            (Look::Skyscraper(0), 27.0, 39.0),
        ],
        _ => &[
            // It stands right behind its own gate.
            (Look::Skyscraper(1), 20.8, -8.4),
            (Look::Skyscraper(3), 12.0, -9.6),
            (Look::Skyscraper(2), 29.5, -9.4),
            (Look::StreetLamp, 9.6, -6.6),
            (Look::StreetHouse(1), 39.0, 0.0),
            (Look::Bus, 36.0, 8.4),
            (Look::Skyscraper(0), 50.4, 24.0),
            (Look::Skyscraper(1), 40.0, 40.4),
            (Look::Skyscraper(2), 28.0, 39.4),
        ],
    }
}

/// The floor of a house: tiles in the shops, and carpet along the corridors of the tower.
pub(super) fn floor(stop: Stop, x: f32, y: f32, level: f32) -> u32 {
    if stop == Stop::Parking {
        // Bare concrete, with what is left of the lines between the cars.
        let is_line = x.rem_euclid(64.0) < 2.0 && y.rem_euclid(96.0) < 64.0;
        let is_worn = noise((x / 3.0) as i32, (y / 3.0) as i32) > 0.7;
        return match is_line && !is_worn {
            true => tone(&PALE, level + 0.6),
            false => tone(&STONE, level * 0.9),
        };
    }
    let is_lobby = stop != Stop::Boulevard && x < 240.0;
    let every = if is_lobby { 16.0 } else { 8.0 };
    let tile = (x / every) as i32 + (y / every) as i32;
    let seam = x.rem_euclid(every) < 1.0 || y.rem_euclid(every) < 1.0;
    let is_missing = noise((x / every) as i32 + 7, (y / every) as i32) > 0.86;
    match (stop, seam) {
        (Stop::TowerBlock, _) if !is_lobby => {
            let is_worn = noise((x / 5.0) as i32, (y / 5.0) as i32) > 0.8;
            tone(if is_worn { &STONE } else { &RED }, level * 0.8)
        }
        _ if is_missing => tone(&STONE, level * 0.6),
        (_, true) => tone(&STONE, 0.4),
        _ if tile % 2 == 0 => tone(&LINING, level + 0.5),
        _ => tone(&STONE, level + 0.3),
    }
}

/// From where to where the snow lies on the tram rails that `art` paints beside the line, in pixels of the map.
pub(super) const RAILS: (f32, f32) = (80.0, 130.0);

/// A road that the snow has not covered, which either goes along the train or away from it. `snow` is how
/// much there is of it here, 0 to 1.
pub(super) fn road(stop: Stop, x: f32, y: f32, goes_along: bool, snow: f32) -> Option<u32> {
    if snow > 0.56 {
        return None;
    }
    let grit = noise(x as i32, y as i32);
    let is_worn = noise((x / 3.0) as i32, (y / 3.0) as i32) > 0.7;
    // The middle of the street and of the one that crosses it.
    let [street, crossing] = match stop {
        Stop::Skyline => [240.0, 192.0],
        _ => [272.0, 200.0],
    };
    let (aside, far) = match goes_along {
        true => (x - street, y),
        false => (y - crossing, x),
    };
    let is_lane = aside.abs() < 1.5 && far.rem_euclid(32.0) < 18.0;
    Some(match is_lane && !is_worn {
        true => tone(&PALE, 2.2 + grit * 0.6),
        false => tone(&COAL, 2.4 + grit * 0.9 + snow),
    })
}
