//! A service yard around the turbine house, a laboratory on the north wall,
//! spent fuel bays in the east and the cable gallery along the south.

use crate::art::Look;
use bevy::prelude::*;

pub const MAP: &str = "\
==            T                    T                   T
==  T
==    s     ################################################
==          #..........#.l......l.#........................#
==   w      #l.........#...b......#.......................l#   T
== #######  #..........#..........#........................#
== #...b.#  #..........#.......s..#...............I........#
== #i...l#  #.....................#........................#
== #.....#  #........I....I.......#........................#
== #.....#  #.s...................#........................#
== ##...##  #.....................#........................#
==    ,     ################...####...I....................#
==,,,,,,,   #...........#.........#........................#
==     ,    #.c.........#..s......#.b......................#
==   c , i  #...........#.........#......................s.#
==     ,    ............#.........#........................#  i
==     ,,,,,............#.........#........................#
==     ,    ............#.I...............................b#
==     ,    #.........c.#............................I.....#
==     ,    #...........#..................................#
==     , w  #bb.........#.........#........................#  T
==     ,    #####...#####.###.....#.......I................#
==,,,,,,,,, #..b........#.........#.......................K#
==   c ,    #.l.........#......I..#..s.....................#
==     ,    #...........#.........#........................#
==     ,    #.........s.#.........#################...###### s
==  ,  ,  F #.....................#.....#..b..........l....#
== ,,,,,    #..........................b#..................#
==  ,  ,    #...I....I..................#.........I........#
==  s  ,    #...........#..................................#  T
==  ,  ,    #...........#.......s.#.............#........c.#
==     , c  #.........bb#....b....#.ll.....c....#..........#
==,,,,,,  i #...........#.........#.............#b.......b.#
==     ,    #####...########################################
==     , w        ,                              ,
==     ,,,,,,,,,,,, i      s                   s ,          T
==           c              ,,,F,,,,,,,,,,,,,,,,,,      s
==            ,,,,,,,,F,,,,,,,                   ,
==                      c     ,,,,,,,,,,,,,,,,,,      w
== T           w                                 i
==         T                 T
==                                    T                  T";

pub(super) const WHEEL_AT: IVec2 = IVec2::new(6, 8);
pub(super) const ENGINE: [IVec2; 2] = [IVec2::new(17, 14), IVec2::new(18, 14)];
pub(super) const ENGINE_AT: Vec2 = Vec2::new(18.0, 14.5);
/// The extraction cradle sits at the foot of the much larger pressure vessel.
pub(super) const PIT: [IVec2; 4] = [
    IVec2::new(47, 15),
    IVec2::new(48, 15),
    IVec2::new(47, 16),
    IVec2::new(48, 16),
];
pub const PIT_AT: Vec2 = Vec2::new(48.0, 16.0);
pub(super) const VESSEL: Vec2 = Vec2::new(44.5, 12.5);
pub(super) const OUT_OF_THE_PIT: IVec2 = IVec2::new(47, 17);
pub(super) const GUARDIAN_AT: IVec2 = IVec2::new(51, 15);
pub(super) const HOUSE: IRect = IRect {
    min: IVec2::new(12, 2),
    max: IVec2::new(59, 33),
};
pub(super) const HALL: IRect = IRect {
    min: IVec2::new(35, 3),
    max: IVec2::new(58, 24),
};
pub(super) const PUMPS: [IVec2; 2] = [IVec2::new(19, 5), IVec2::new(54, 30)];
pub(super) const SLEEP_AT: [IVec2; 9] = [
    IVec2::new(42, 17),
    IVec2::new(49, 12),
    IVec2::new(49, 21),
    IVec2::new(39, 15),
    IVec2::new(47, 6),
    IVec2::new(53, 14),
    IVec2::new(44, 20),
    IVec2::new(29, 6),
    IVec2::new(56, 12),
];

/// Rectangles of floor occupied by the furniture, in whole cells.
pub(super) const FURNITURE: &[(Look, i32, i32, i32, i32)] = &[
    (Look::CoatStand, 20, 22, 1, 1),
    (Look::Bench, 13, 26, 1, 2),
    (Look::Bench, 13, 29, 1, 2),
    (Look::GlassTank { broken: false }, 14, 5, 1, 1),
    (Look::GlassTank { broken: true }, 16, 5, 1, 1),
    (Look::GlassTank { broken: false }, 14, 7, 1, 1),
    (Look::Workbench, 22, 4, 1, 2),
    (Look::Drums, 23, 12, 1, 1),
    (Look::Drums, 25, 30, 1, 1),
    (Look::Drums, 38, 31, 1, 1),
    (Look::PalletStack, 46, 31, 1, 1),
    (Look::Trolley, 25, 20, 1, 1),
    (Look::ControlDesk, 28, 4, 2, 1),
    (Look::ControlDesk, 44, 3, 2, 1),
    (Look::ControlDesk, 49, 3, 2, 1),
    (Look::ControlDesk, 47, 23, 2, 1),
    (Look::Drums, 58, 6, 1, 1),
    (Look::Drums, 32, 13, 1, 1),
    (Look::Drums, 22, 20, 1, 1),
    (Look::Drums, 56, 27, 1, 1),
    (Look::PalletStack, 43, 27, 1, 1),
    (Look::PalletStack, 54, 32, 1, 1),
];
pub(super) const LOCKER_AT: IVec2 = IVec2::new(17, 3);
pub(super) const VENTS: [IVec2; 6] = [
    IVec2::new(16, 14),
    IVec2::new(20, 14),
    IVec2::new(37, 12),
    IVec2::new(51, 12),
    IVec2::new(44, 27),
    IVec2::new(27, 8),
];

/// The black start travels along the ochre bus to the hall, with two branch circuits.
pub(super) const LAMPS: &[(IVec2, f32)] = &[
    (IVec2::new(18, 16), 0.1),
    (IVec2::new(18, 23), 0.4),
    (IVec2::new(18, 30), 0.6),
    (IVec2::new(23, 27), 0.8),
    (IVec2::new(29, 27), 1.0),
    (IVec2::new(29, 21), 1.2),
    (IVec2::new(29, 14), 1.4),
    (IVec2::new(29, 7), 1.6),
    (IVec2::new(21, 6), 1.8),
    (IVec2::new(15, 8), 2.0),
    (IVec2::new(37, 28), 1.4),
    (IVec2::new(44, 29), 1.6),
    (IVec2::new(52, 29), 1.8),
    (IVec2::new(57, 28), 2.0),
    (IVec2::new(36, 18), 2.1),
    (IVec2::new(40, 13), 2.4),
    (IVec2::new(43, 20), 2.7),
    (IVec2::new(51, 21), 3.0),
    (IVec2::new(56, 14), 3.3),
    (IVec2::new(51, 8), 3.6),
    (IVec2::new(44, 6), 3.9),
    (IVec2::new(49, 16), 4.2),
];
