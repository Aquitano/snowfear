//! The research facilities. Clean halls, and what was kept in them. The signs are those of the maps in `stops`.

use bevy::math::IVec2;

use crate::art::{Look, institute::Piece};

/// A hall along which one gets to everything, and rooms behind doors on both sides of it. The locker that
/// counts is behind two of them.
pub(super) const LABORATORY: &str = "\
==  T                       T
==     d       a
==  ######################
==  #l..#.....#.......#.K#
==  #...J..O..#..b....#..#
==  #.s.#.....J....s..#..#
==  #####.....#.......J..#
==  #...#######..#########
==  #.n.#................#
==  #...J...n.......n....#
==  #c..#................#
==  #########..###########
==L          ,,
==           ,,   ########
==,,,,,,,,,,,,,,, #..k..l#
==,,,,,,,,,,,,,,,,...n..s#
==           ,    #......#
==    T      ,    #b..c..#
==  i        ,    ########
==       m   ,
==L   s      ,   D     m   T
==           ,
==    w      m      b
==  T     d        T";

/// Cells along both sides, and a corridor all around the middle, so nobody is ever caught at its end. What
/// counts is in the middle: from the south one walks in, and the door on the far side is short and loud.
pub(super) const WARD: &str = "\
==  #######################
==  #l..s#..b.#c...#..w..l#
==  #.n..#..n.#..n.#...n..#
==  ##.####J####.#####J####
==  #.....................#
==  #.....................#
==  #....#############....#
==  #....#s.k......k.#....#
==  #....#..n.....n..#....#
==  #....#.....O.....#....#
==  #....#...........J....#
==  #....#b.........K#....#
==  #....#####...#####....#
==  #.....................#
==L ......................#
==,,......................#
==,,......................#
==  ......................#
==  #.....n.......n.......#
==  ##.####J####.#####J####
==  #....#....#....#......#
==  #.nc.#s.n.#.nb.#..n.s.#
==  #w..l#b...#..l.#k....c#
==  #######################";

/// The dishes stand where nobody can hide, and the hut from which they were turned is small. Whoever flew
/// out from the pad left what did not fit.
pub(super) const ARRAY: &str = "\
==   T     a       a       T
==
==       D      D      D
==
==  a            ,        a
==      s   m    ,  c
==               ,
==  ########     ,
==  #l.k..K#     ,      D
==  #......#     ,  s
==  #.n..b.J,,,,,,
==  #.k....#  ,,
==  ###..###  ,,     D
==L    ,,     ,,
==,,,,,,,,,,,,,,,,,,,   m
==,,,,,,,,,,,,,,    ,
==      ,           ,
==  w   ,    m
==      ,             b
==L  b  ,                p
==  i   s      c     w
==
==
==  T     d          m    T";

/// The middle of the helipad there, in cells of the map.
pub(super) const PAD: IVec2 = IVec2::new(22, 18);

/// One hall with room to run between the tanks, and a store behind it. The way in is as wide as three
/// people, so nobody is caught in a door.
pub(super) const VAULT: &str = "\
==  T       d          T     T
==     #######################
==     #.....................#
==     #.....................#
==     #...O.............O...#
==     #.....................#
==     #.....................#
==     #.....................#
==L    #.....................#
==,,,,,......................#
==,,,,,..........@...........#
==,,,,,......................#
==L    #.....................#
==     #.....................#
==     #.....................#
==     #...O.............O...#
==     #.....................#
==     #.....................#
==     ##########J############
==  s     #c............s.l#
==        #s..bc..........K#
==   w    ##################
==  T      d        T      T";

/// What stands beyond the edges of its maps.
pub(super) const BACKDROP: &[(Look, f32, f32)] = &[
    (Look::Institute(Piece::Dome), 40.5, -4.0),
    (Look::Institute(Piece::Dish), 40.0, 5.0),
    (Look::Institute(Piece::Dome), 40.5, 14.0),
    (Look::Institute(Piece::Dish), 13.0, -10.0),
    (Look::Institute(Piece::Dish), 25.0, -10.0),
    (Look::Institute(Piece::Trench), 37.6, 0.0),
    (Look::Institute(Piece::Trench), 37.6, 8.0),
    (Look::Institute(Piece::SmallDish), 14.0, 23.5),
    (Look::Drift { large: true }, 26.0, 23.0),
];
