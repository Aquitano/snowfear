//! The places at the end of a branch line. Each has one big one that waits in the open, at the `@`, and
//! ground that is good for something against it. The other signs are those of the maps in `stops`.

/// The lane leads straight into the casting yard, where the trucks stand so that whoever charges runs
/// into one. The quiet way goes around behind the hall, which is open at its far end, and on to the coke
/// store behind the tank.
pub(super) const FOUNDRY: &str = "\
==  T    o     d    T     T
==
==   ,,,,,,,,,,,,,,,,,,,,,
==  ,,                   ,  T
==  ,  ################# ,
==  ,  #l..#..s....c..l# ,
==  ,  #...#..I....I...# ,
==  ,  #.b.#...........,,,
==L ,  #...J..I.b..I..s# ,
==  ,  ##.######J####### ,
==  ,    ,         M     ,
==       ,            s  ,
==,,,,,,,,,,,,,          ,
==            @     W    ,
==       m               ,
==                       ,
==  s    W               ,
==                       ,
==                     H ,
==    b        W         ,
==L       s         s    ,
==                   #####,
==    W       o      #Ksc#,
==  T                #....,
==       p     T     #####
==  T         d    T       T";

/// Nobody freezes near a tree, and nobody can fight between them. The road runs through the glade to the
/// saw, which is open at both ends. The trees around it lead from one to the next, as long as they stand.
pub(super) const SAWMILL: &str = "\
==  T    T    T   T    #####
==     T    w       T  #K.w#
==  T             T    #..b#
==       T    T      T ##.##
==    w          T
==  T    T              T
==         w         w
==     T              T    T
==
==                  ########
==    T             #w..s.w#
==L                 #......#
==,,,,,,,,,,,,,,,,,,........
==            @     #......#
==                  #l.b..w#
==     T            ####.###
==       p               ,
==  T              T     , T
==       T   T   T     w ,
==    w                T ,
==  ######     w         ,
==  #l..w#           T  ,
==  #b....,     T     e    T
==  ######   T      w    T
==    T    T    T    T   T";

/// Every gust can be waited out in one of three huts, whose wide doors look at the same open ground. The
/// lamps beside them show where they are. The cellar of the round house only opens to the back.
pub(super) const OBSERVATORY: &str = "\
==     a       a       a     T
==   T                i
==        ######    i   Y  i
==   a    #c..l#      i
==        #....#             a
==        #s..b#   a  i
==       L##..##
==          ,,      #######
==          ,,     ##.c.c##
==          ,,    ##.......##
==          ,,    #.........#
==          ,,   L##...I...#####
==,,,,,,,,,,,,,,,,..........#.K#
==          ,@,,,,..........#..#
==          ,,    ##.......##.c#
==          ,,     #l.....s##.##
==          ,,     ##.b.c.## ,
==       L##..##    #######  ,
==        #....#            ,,
==   a    #c..w#   a      ,,
==        #l..c#        ,,
==        ######   i  ,,     a
==  i         ,,,,,,,,
==      a                 T
==  T        a     d       T";

/// A row of barges was sunk here to keep the ice off the line. The big one stands on a floe with ice on
/// every side. The stones lead to the first barge, and the mole always carries, but it is a long way.
pub(super) const BREAKWATER: &str = "\
==  T   o  -------------- T
==    ---------------------
==   ---------------########
==   ---   ---   ---#c..#.P#
==   --- b --- s ---....#..#
==   ---   ---   ---#.s.#..#
==   ---------------#####.##
==   -----------------------
==L  -----------------------
==   -----------------------
==   -------     -----######
==   ------       ----#K..c#
==,,,------   @   ----.....#
==,,,------       ----#s.b.#
==   -------     -----###.##
==   ------------------- ,
==   ------------------- ,
==   -  s --------------,,
==   -    -------------- ,
==   ------------------- ,
==L      ------------    , T
==,,,,,          ,,,,,,,,,
==    ,,,,,,,,,,,,     R
==  w      o       s    w
==  T    d      T         T";

/// A station drowned from the platforms down. The pump room is dry, while the lower concourse
/// alternates between a walkable floor and black water when the crew reroutes the power.
pub(super) const FLOODED: &str = "\
==  T      - - - - -       T
==         - - - - -
==   ######     #######
==   #x...#     #f....#
==   #....#-----#.....#
==   #....#-----#.....#
==   ###J######-######
==       ..........
==,,,,,,....@.....,,,,,,
==,,,,,,...QK.......,,,,
==   ######-######
==   #K...#-#....l#
==   ...............
==   ######-######
==      - - - - -
==L     - - - - -
==,,,,,,,,,,,,,,,,,,,,
==   w       s       T
==  T      d      T";
