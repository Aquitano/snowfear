//! The ice desert. Flat, white and loud under the boots. The signs are those of the maps in `stops`, but
//! `o` is a block of ice here, `X` a rock that nothing gets through from below, and `C` a freight sledge.

use crate::art::{Frozen, Look};

/// The wind has swept two pools bare. There is hardly anything to stand behind, and what can be taken lies
/// far apart, so one is always on the way from one to the next. The hut has the only floor.
pub(super) const ICE_SHELF: &str = "\
==    a        a         a
==                 d
==  d        m          s
==       o
==            -----
==           -------    o
==   a      ---------
==           -------
==L           ----      w a
==    s             m
==,,
==,,,,,,     X          c
==,,,,,,,,,
==      ,,,,,,
==   o      ,,,,
==            ,##.##
==  m          #...#     a
==     ----    #b.l#
==    ------   #####
==    -------       m    s
==L    ----     d
==         c              o
==  a             a
==       d     w        a";

/// They drove in one line, and it is still there. Between the sledges one is out of the wind, and out of
/// sight of nobody.
pub(super) const CARAVAN: &str = "\
==  a       a        a
==
==        b
==  d        C   s    d
==
==       m            o
==    s            m
==                      a
==L
==     e  w   C   s
==                   X
==,,,
==,,,,     b     m
==   ,,,            w
==  a   ,,
==       ,   C   w
==     X ,          c
==  w    ,
==L      ,        s     a
==        ,
==  d   m ,           d
==        ,   C  lb
==        ,         X
==   c          K
== o                   o
==          o";

/// Nothing gets at anybody from below on the floors of the huts, and everything worth taking is in them. So
/// one runs from one to the next and gets one's breath back there.
pub(super) const DRILL_CAMP: &str = "\
==   a       d        a
==        #####
==   m    #l.b#    s
==        #.n.#
==        ##.##         a
==
== d          c    #####
==    o            #w..#
==                 ..n.#
==L    m           #b.l#
==                 #####
==,,,,    s
==,,,,,,,        e       d
==,,,,               m
==       #####
==  X    #...#      o
==       #.c..         s
==       #s..#   #####
==L      #####   #..K#
==    m          #c..#
==               ##.##
==  a      w            a
==     d       m     d
==  b      o        c";

/// The biggest room of all, with rock in it that stands far enough apart to run around. The locker is where
/// the last ones have left it, on a sheet of their floor.
pub(super) const CREVASSE: &str = "\
==   o    d       o        a
==
==  a                     o
==          X         X
==
==     X
==                        a
==L             s
==                    X
==         X
==  s
==,,,,
==,,,,,,,      @          K
==,,,,
==
==       X           X
==                         o
==            c
==L   a                X
==     X
==              X
==                       a
==  o
==       d          w      o
==   a       o        d     ";

/// What stands beyond the edges of its maps.
pub(super) const BACKDROP: &[(Look, f32, f32)] = &[
    (Look::Frozen(Frozen::Ridge(0)), 33.5, -4.0),
    (Look::Frozen(Frozen::Ridge(1)), 34.5, 5.0),
    (Look::Frozen(Frozen::Arch), 35.0, 14.0),
    (Look::Frozen(Frozen::Spire(2)), 33.0, 20.5),
    (Look::Frozen(Frozen::Mast), 16.0, -9.0),
    (Look::Frozen(Frozen::Spire(0)), 24.5, -9.0),
    (Look::Frozen(Frozen::Spire(1)), 9.5, -9.5),
    (Look::Frozen(Frozen::Spire(3)), 29.5, -8.5),
    (Look::Frozen(Frozen::Dune { large: true }), 13.0, 25.0),
    (Look::Frozen(Frozen::Ridge(1)), 25.0, 26.0),
];
