# Round 6: the new content of one night

Design only, written 2026-12-25 for two builders who work at the same time. Part 1 is the train, part 2 is places and landscape. Numbers are first guesses that fit `docs/playtest.md`. Where the code disagrees with a name used here, the code is right.

Do not tell the owner what the new stops hold. He wants to find it.

## What both parts share

Three files are touched by both. Keep to these rules and the merges stay additive.

| File | Part 1 adds | Part 2 adds |
| --- | --- | --- |
| `src/art.rs` (`Look`) | `Look::Wheels(u8)`, `Look::Bars(u8)`, `Look::Plates`, `Look::Shelf`, `Look::UpgradePlace(Upgrade)` in one block after `HotRadiator` | Its looks in one block after `BellTower` |
| `src/train.rs` | `FIXTURES`, `Place` (pillars), nothing in `Kind` | Two entries at the end of `Kind`: `LemonTree`, `Searchlight` |
| `src/interact.rs` (`Action`) | `Action::Upgrade(Upgrade)` | `Action::Brazier` |

Part 1 owns `run.rs` (except three lines, see weather and `Q`), `rival.rs` (except one line, see weather), `fire.rs`, `feed.rs`, `room.rs`, `furnish.rs`, `dread.rs`, `art/cars.rs`, `art/hull.rs`, `art/boiler.rs`. Part 2 owns `stops.rs`, `spots.rs`, `scenery.rs`, `country.rs`, `journey.rs`, `visitors.rs`, `learn.rs`, `art/halts.rs`, `art/spots.rs`, `art/wilds.rs`, `art/district.rs`.

## Part 1: the train

### What I decided

Three upgrades with two levels each, so six times that somebody throws the last piece in. All three work like the radiator: a place on the train that is drawn as an empty frame, takes one piece every 0.4 s out of bag and stores while E is held, fills up from below, and ends with a bang and a changed picture. No page, no recipe, no drawing to find.

| | Wheels | Bars and plates | Shelves |
| --- | --- | --- | --- |
| Covers | speed | windows and walls | room |
| Place | the rear driving wheel of the engine, from the platform at `(4, -3)` | far wall of the living car at `y = 5.0`, where the other cars have their radiator | far wall of the living car at `y = 7.2` |
| Level 1 | 6 wood, 14 scrap | 6 wood, 8 scrap | 8 wood, 2 scrap |
| Level 2 | 8 wood, 24 scrap | 4 wood, 16 scrap | 12 wood, 4 scrap |
| Prompt | `wheels` and what is missing | `bars`, then `plates` | `shelves` |

The prompt is the word the radiator has today (`interact.rs:182`) with the same counts of missing wood and scrap. The level is not written anywhere. It is seen on the thing: one or two lit rivets on the frame.

All six together cost 44 wood and 68 scrap. The three radiators cost 32 and 38, the organ gun 8 and 26. So nobody has everything, and every level is a choice against a gun, a watchdog or 8 rounds a scrap.

### 1. Wheels

**Effect.** Full drives at 1.9 today. Level 1 makes that 2.2, level 2 makes it 2.5. Low and normal stay as they are. It burns what it burns today, and the boiler gets hot as fast as today.

| | Today | Level 1 | Level 2 |
| --- | --- | --- | --- |
| A ride at full | 23.2 s, 3.6 coal | 21.4 s, 3.3 coal | 20.0 s, 3.1 coal |
| A ride at normal | 35 s, 2.3 coal | the same | the same |
| From the lamp (240 m) to gone (600 m), first meeting | 13.3 s, 2.0 coal | 8.0 s, 1.2 coal | 5.7 s, 0.9 coal |
| The same against a train of rank 3 (1.6) | 20 s, the boiler is about to burst at 21 | 10 s | 6.7 s |

**Why only full.** I wanted the whole train faster and checked it. The other train starts 510 m behind and closes 27 m a second at normal, so it is alongside after 18.9 s, with 16 s of the ride left. It only comes alongside with more than 13 s left (`TOO_LATE`). At a normal notch of 1.05 it would already arrive too late on every ride, and the boss of the game would never come again. So normal cannot move at all. Full is the notch one opens to run, and that is where speed counts. It also leaves the coal of a careful player exactly where it is.

**What it does for the hunt.** Each win makes the other train 0.05 faster. By rank 3 nobody gets away today before the boiler bursts. With wheels one can. So the upgrade keeps running away possible in later rounds, and running still only puts the meeting off for two rides.

**Picture.** The rear driving wheel of the engine is the place. Empty it is the present wheel with a bare hub. Level 1: red spokes and a second rod. Level 2: a larger rim and a brass cap, and the chimney throws its smoke twice as far back at full. Check that the wheel is in the picture from the platform before anything else. If the engine does not show a wheel on the near side, hang a gear case on the front wall of the living car at `x = 0.5` and draw the same two steps there.

**Outside at a stop.** This is the only place that is filled from the platform. It is two tiles from the door, in the cold, while the clock of the visitors runs. During a ride nobody can reach it. That is meant: it is work for a stop, as the cold cars are work for a ride.

**With four.** One stands at the wheel, the others search. Stores are shared, so anybody feeds it. Two people at one place take turns piece by piece, as at a radiator.

**Code.** `Run::pace()` in `fire.rs` adds `0.3 * level` when the notch is full. `rival.rs`, `journey.rs` and the sound all ask there, so nothing else changes. The test at `rival.rs:1103` still holds.

### 2. Bars and plates

**Level 1, bars.** Iron bars in front of every window of the train. A face needs 7 knocks instead of 4 until the glass breaks. The wait between two knocks never goes under 0.7 s (today it would shrink to nothing after the seventh). In seconds for a visitor of a later wave: 5.2 s today, 7.7 s with bars. A blow still sends it back. The bars bend a little with every knock, in three steps, so one sees how long they hold. Visitors who break into a won car that is cold still do so without knocking, bars or not. A cold car stays the weak place, or heating would be free.

**Level 2, plates.** Riveted plates on the outside of the cars, a guard around the stove and a collar on every machine. A machine breaks after 5 blows instead of 3. A blow against the stove costs 5 s of fire instead of 9. This counts against visitors and against the crew of the other train.

**Picture.** Empty: a folded grille on the wall under the window. Level 1: bars on all windows, seen from inside and from the platform. Level 2: plates with rows of rivets on the near side of the hull at a stop, and brass guards on stove and stations.

**With four.** Visitors and crews grow with the number of people (`for_two`, and `friends * (2 + trips)` at stops). Four people also stay longer at a stop, because somebody is always still outside. Bars are for exactly that. Two can hold the side door while nobody has to watch four windows.

**Code.** `Face::climbs` and the faces of a ride (`dread.rs`) take `patience` from the level in `Run` when they are spawned. The floor of 0.7 s goes into `dread.rs:298`. Blows on machines and stove are two numbers in `strangers.rs` or `rival.rs`, wherever "three blows" and "9 s" live.

### 3. Shelves

**The decision on "wider".** Not tonight, and not a fifth car either.

| Way | What it touches | Hours of an agent | Verdict |
| --- | --- | --- | --- |
| Real widening | `TRAIN_WIDTH` in 60 places in 19 files, every picture of hull, floor, roof, door and ice, the deck of the other train (`DECK_X = 7`), and every stop, because the maps begin at `x = 4` | 10 to 14, and the pictures are most of it | No. It is a week of small faults for one more row of tiles |
| A fifth car | `CARS` sizes the arrays of heat and ice, `Compartment::ALL`, the board beside the stove (a fifth switch at `2.55 + 0.42 * 4` runs off the wall), the camera in the doorway, the far lamp, 3,357 lines of played rounds, and a quarter more of everything the performance agent is counting right now | 4 to 6 | Not tonight. It is the right real answer, and it fits "one can build more than one can power". Next round, as a saloon car with nothing bolted down |
| Shelves | `Place` and `furnish.rs`, one picture | 1.5 to 2 | Yes |

A won car has 36 tiles and about 28 of them are free. All four cars together have more than 100. What is short is floor in the living car, where everybody stands because it is the only one that costs no coal. Eleven found things, one tile each, take that floor away. Shelves give it back.

**Effect.** A board runs along the far wall under the windows. Today a car has 4 places on the wall, at its pillars, and only pictures, clock and coat hang there. With shelves it has 8, the 4 new ones under the windows (`WINDOWS`), and every found thing that takes one tile can stand on them: radio, cactus, lantern, boots, toy train, tinned pears, chair not. Level 1 is the living car, level 2 every car that is won. What stands on a shelf gives the same warmth as on the floor. No number changes.

**Felt at once.** Q with a found thing in the hand snaps to the shelf when the pointer is near the far wall. The blueprint of the shelf shows the four free places as dots.

**With four.** Four bodies in 36 tiles are the reason for this upgrade. It is the cheapest of the six, so it comes early.

**Code.** `Place::pillar` gets a second list. `Make` gets `on_a_shelf: bool` for the six small things, and `fits` in `furnish.rs` asks for the level. Things are drawn at `FLOOR + 9` against the wall.

### The common place

One mechanism for all six, built first:

- `enum Upgrade { Wheels, Armour, Shelves }` and `Socket::Upgrade(Upgrade)` beside `Socket::Radiator` in `run.rs`.
- In `Run`: `upgrade_level: [u8; 3]` and `upgrade_paid: [Cost; 3]`. `project` gives the price of the next level, or nothing at level 2. `pay` raises the level with the last piece and empties `paid`.
- `feed.rs` and `interact.rs` treat it as they treat the radiator (`Mouth::Socket`, `AT_A_RADIATOR`, `Cue::RadiatorFills`). The last piece gets the bang and the ring of steam that a won car gets, without the banner.
- `room.rs` draws the place as the radiator is drawn: `art.lower_part(look, share)` over the blue frame.
- Wheels is an entity outside the cars. It needs its `Action` reachable from the platform, as the bell has it in `spots.rs`.

### Order

Each step ends in a game that is whole.

1. The common place, with **wheels** level 1 and 2. One function for the effect, and it is what he asked for first.
2. **Bars** (level 1 of the second place).
3. **Shelves** level 1, then level 2.
4. **Plates** (level 2 of the second place).

Stop after 3 if the night is short. Then the second place has one level and shows one rivet.

Honest hours: common place 1.5, wheels 1, bars 1.25, shelves 2, plates 1, played rounds and review 1. About 8.

### Left out

- Real widening and the fifth car, see above.
- A faster normal notch. It kills the meeting with the other train.
- Shutters that keep everybody out. Visitors need a way in, or staying costs nothing.
- A page that lists upgrades. The places are on the train and show what they take.
- Upgrades for the other train's driver. He gets `line` already.

### So that it does not get easy

The careful bot (25 of 28 to five stops, 8 to 10 minutes, gone before the first call) buys nothing and must still get 24 or more of 28. `cargo test how_the_bots -- --ignored --nocapture` after every step.

- Wheels do not touch a ride at normal, which is all the bot drives. Coal table unchanged.
- Bars and plates only count once visitors or a crew are aboard. The careful player has left by then. They help the group that dawdles, and that group still loses warmth at the side door.
- Shelves change no number.
- `cargo test how_hard -- --ignored --nocapture` with plates: the 354 warmth of the second meeting must not fall under 300. If it does, plates give 4 blows and 6 s.

### Lockstep

- Level and paid pieces live in `Run`. They change only through the same inputs as the radiator, in turn order.
- A face takes its patience from `Run` when it is spawned, not from anything a picture keeps.
- The bend of the bars and the pips are read from `knocks` and the level. Nothing is written back.
- The new pace goes through `Run::pace()` alone. Do not add a second place that knows the speed.
- No new dice.

## Part 2: places and landscape

### What I decided

Three new stops and three axes for the landscape. Each stop has its own prize behind a new letter `Q`, a container of its own look at the far end. `Q` holds one fixed thing that is in no other locker (`Kind::only_at() -> Option<Stop>`, taken out of `still_out_there`).

New stops enter `Stop::ALL` and are dealt like the others, so one of them can be the very first stop. All three work with the one crawler of a first stop, because each brings its own people.

| | Glasshouse | Camp 12 | Pit 4 |
| --- | --- | --- | --- |
| Structure | two long houses of glass | a watchtower whose lamp still turns | a gallery into the hill |
| Trick | warm inside while the sun is up, and they sleep in the warmth | nobody steps into the moving light | fires one lights with one coal, as steps into the dark |
| Only there | a lemon tree | a searchlight for the train | a pit lamp, and the most coal in one place |
| Hours | 1.5 | 2.0 | 2.5 |
| Wind | 0.1 | 0.3 | 0.0 |
| Riches (coal, wood, scrap) | 1, 3, 2 | 2, 2, 3 | 3, 1, 2 |
| About (route page) | "Glass, and green behind it." | "The lamp on the tower still turns." | "It goes a long way in." |

### 1. Glasshouse

**Map**, 22 wide. New letters: `g` a bed of plants (blocked, indoors), `Q` the prize.

```
==  T        d     T
==    ################
==    #g.g.g.g.g.g.Q.#
==    #..n.......n...#
==    #g.g.g.g.g.g.g.#
==    ###.############
==       ,     w  m T
==L      ,  ########
==       ,  #l.g.g.#
==  s    ,  #..n...#
==       ,  J.g.g.b#
==,,,,,,,,  ########
==,,,,,,,,,,,,,,
==        ,    ,  o
==  b     ,    ,   m
==    ####.####.####
==    #g.g.g..g.g.g#
==L   #...n.....n..#
==    #g.g.g..g.gK.#
==    ##############
==  w     T       c
==   T    m   H    T
==       d      T
```

**Trick.** While the sun is up (`daylight(hour) > 0`), an indoor tile there gives 3 warmth a second times the daylight, and the cold takes nothing. The edge of the screen thaws, the breath stops, the floor inside is painted as dark earth without snow, the plants are green. At night it is a cold shed with black plants. Everybody on an `n` sleeps by day (the rule of the Dead express: blows one after the other, a dash or a shot wake those who are near) and is awake at night. So by day it is a second warm room with sleepers in it, and at night it is a trap. The clock on the route page already tells when one arrives.

**Far end.** `Q` is 21 tiles from the door, at the end of the far house, past two sleepers. The lemon tree is furniture of one tile and holds 10 warmth for everybody instead of the 4 of other found things. It is green on a train of iron.

**Used as it is.** `#`, `.`, `J`, `l`, `K`, `b`, `n`, `m`, `c`, `s`, `w`, `H`, `T`, `L`, `o`, `d`, the sleepers of `spots.rs`, `daylight`, `indoors`.

**New.** `Ruin::Glass` (iron frame, panes one sees through, no `Hides`; shots still stop at it, as at every wall), `g`, `Q`, the warmth by day (one rule in `cold.rs` or `spots.rs`), `Kind::LemonTree`. The first call of the visitors comes 1.5 times as late there by day.

### 2. Camp 12

**Map**, 25 wide. New letter: `Z` the watchtower (blocks 3 by 3, `Look::Watchtower` exists in `art/district.rs`).

```
==  T    d        T
==        m   m
==   #####      l     T
==   #l.c#   m     s
==   #...#       m
==   #b..#  m  m  m
==   ##.##
==L           m  m  #####
==      m  m        #.lQ#
==    s             #...#
==                  ....#
==,,,,,     Z       #.b.#
==,,,,,,            #####
==      m  m   m
==   w          m    s
==        m  m
==   ######      m
==   #c..s#   b     T
==   #....#        w
==L  ##.###   m
==        s      c
==  T        d       T
==     T        T
```

**Trick.** A round patch of light travels over the yard in a ring around the tower: 7 tiles to each side along the map's width, 8 along its length, once round in 40 s, at the platform 5 s after the train stands. It is a flare whose middle moves: nobody steps within `FEARED` (4.4 tiles) of its middle, and those it reaches step aside. They stand in rows as at a roll call and wait (`wait()`, as the queue does) until somebody comes close outside the light or hits them. So one walks with the light, 1.2 tiles a second, and the rows open in front and close behind. Whoever stops at a locker falls out of it and has 40 s until it comes round again. Players learnt at the second stop that they do not step into a flare, so this needs no word.

**Its own people.** `4 + 2 * trips` of the `m` are filled, at most all 19, plus what friends add today. The dealt crowd of the land is dropped there, as it is cut at the express.

**Far end.** The hut on the far side, 23 tiles from the door, lies on the ring. Its door looks at the tower. `Q` holds the searchlight: furniture of one tile for a won car. At a stop it throws a patch of light in front of the side door, and the first call of the visitors comes 1.3 times as late (200 s becomes 260 s at a first stop, 120 s becomes 156 s later).

**Used as it is.** The repelling of `flare.rs`, `wait()` of the queue, `Glow`, `Look::Watchtower`, `Look::PerimeterWall` and `Look::Barriers` as backdrop, `Ruin::Sheet` for the huts.

**New.** `Z`, the moving light (one component with the seconds since arrival and one system, about 60 lines beside the floodlights in `spots.rs`), `Kind::Searchlight`.

### 3. Pit 4

**Map**, 29 wide. New letters: `r` a fire basket (blocked), `X` solid rock (blocked, no picture of its own, painted as a dark face with snow on top).

```
==  T      T     d      T
==     o       T     T
==  T     R   m    o
==      XXXXXXXXXXXXXXXXXXXXX
==   s  XXXXXXXXXXXXXXXXXXXXX
==      XXXXXXXXXXXXXXXXXXXXX
==  w   XXXXX#####XXXXXXXXXXX
==      XXXXX#l.s#XXXXXXXXXXX
==L   R XXXXX#.n.#XXXXXXXXXXX
==      #######.#############
==   c  #.r.....r.....r....c#
==,,,,,,...........n.......Q#
==,,,,,,#...b..........c.c.c#
==      #############.#######
==  b   XXXXXXXXXXX#.n.#XXXXX
==      XXXXXXXXXXX#s.K#XXXXX
==L     XXXXXXXXXXX#####XXXXX
==   w  XXXXXXXXXXXXXXXXXXXXX
==      XXXXXXXXXXXXXXXXXXXXX
==  T     T   m    o
==     d         T      T
```

**Trick.** Under the hill it is as dark as a tunnel (`mood.roofed`, which only the station sets today, for every indoor tile of this stop). A fire basket takes one coal out of the bag with E held for 0.6 s and burns 50 s: light, and 5 warmth a second within 2.5 tiles. The first one, two tiles inside the mouth, burns when the train arrives and lasts 60 s, so one sees what they are. The next stands six tiles further, the third six beyond that, and the coal lies behind the third. The cold in there is the cold of the land without wind. So the way in costs coal to get coal, and each basket is a place to stand while the bag is carried out in a chain.

**Far end.** Four heaps at the face, 23 to 27 tiles from the door, so each has the 1 to 3 pieces more of a hard stop. About 12 to 24 coal for 2 to 4 coal in baskets, which puts it beside the best three stops of today (10 to 22) and makes it the slowest to empty. `Q` at the face holds the pit lamp: everybody carries a small warm light from then on, outside, in tunnels and in cars without lamps. It is a picture and costs nothing.

**Used as it is.** `#`, `.`, `n`, `l`, `K`, `b`, `c`, `s`, `w`, `T`, `o`, `R`, `d`, `L`, `sift`, `Loot::Made` as the station's counter uses it, `Ruin::Concrete` with a darker tone for the walls.

**New.** `r` with `Action::Brazier`, `X`, the roof for a second stop, `Recipe::PitLamp` (cost 0, like the counter) and the light on the figure. The first call of the visitors comes 1.5 times as late there. That is the long place with warm spots the owner asked for on 2026-12-24.

### The landscape

Three things change over an evening, each in stretches that hang together. None adds a system that runs every frame, a light, or more things in the picture at once.

**1. Three lands, and the ride shows the one it leads to.** Today a sight is drawn at random between two plains, so every ride looks like every other. Each stop gets a land, and from the moment of leaving the country ahead is dealt from that land only. What is already dealt (about 7 s of ride) passes first, so the land changes under way.

| Land | Stops | Sights of today | New sights from pictures that exist | Plain stretches |
| --- | --- | --- | --- | --- |
| Woods | Timber camp, Bell village, Frozen lake, Glasshouse | Forest, Felled | Stumps and a laid table (`Stumps`, `LaidTable`) | always a tree, half the length |
| Works | Halt 14, Breaker's yard, Cold store, Signal box, Pit 4, Object 9 | Mains, Cooling, Boilers, Sidings, Pylons | Dead wagons on a siding (`DeadWagon` three in a row) | markers, tanks |
| Waste | Weather post, Dead express, Camp 12 | Checkpoint, Estate, Portal | Rows of snow stakes with instrument boxes, a sound mirror, a watchtower behind a wall (`SnowStake`, `InstrumentBox`, `SoundMirror`, `Watchtower`, `PerimeterWall`) | long and empty, large drifts |

`Country` gets `land`, set when the train leaves. `next_scene` draws from the sights of that land.

**2. Weather for a ride and the stop after it.** Rolled once on leaving, from the dice of the run: clear 6 in 10, light snow 3 in 10 (`motion.storm` 0.25), heavy snow 1 in 10 and only once the land is hard (0.45). It holds until the train leaves the next stop. The sky already greys with `storm` and the flakes already follow it, so this is one value. It has to stay a picture, and that sets the numbers: above 0.5 `storm` takes warmth (`cold.rs:187`) and wakes sleepers (`strangers.rs:972`), so no weather goes above 0.45. `rival.rs:548` pulls `storm` towards what the other train wants on every step. The weather is the floor of that value there, one line, and the only one part 2 writes in `rival.rs`. A stop with wind (`Stop::wind` 0.2 or more) never shows a clear sky once the land is hard, so what one sees agrees with what one loses.

**3. Ground.** `Look::Snowfield(kind)` has kinds already. Tie them to the land instead of to chance: needles and dark patches in the woods, soot and sleepers at the works, wind ripples in the waste. The ground of a stop is painted once when it is made, so tinting it by land (soot within 6 tiles of the platform at the works, bare earth under trees in the woods) costs nothing while playing.

The clock adds the fourth change by itself: morning, dusk at 16:12, night.

**Performance.** No new sight has more than 12 pieces or a light. No sight blocks, holds loot, or is asked by anything that plays. The number of sights dealt at once stays as it is. Weather uses the flakes that are there.

### Order

1. **Lands** (1 hour, `scenery.rs` alone). The rides differ at once.
2. **Glasshouse** with `Q` (2 hours).
3. **Camp 12** (2 hours).
4. **Weather** (45 minutes).
5. **Pit 4** (2.5 hours).
6. **Ground** by land (45 minutes).

That is about 9 hours, more than one night of one agent. The line to cut is after 4. Pit 4 is the largest and the first to wait for the next round.

### Left out

- A loading crane with a crate one winds down. Good, but a fourth stop is not built tonight.
- Weather that costs warmth on its own. `chill` and the wind of a stop do that, and the storm of the other train.
- A name for the land on the route page. He dislikes text, and one sees it.
- New creatures. Each stop uses the ones there are.
- New sights that need new pictures.

### So that it does not get easy

- The glasshouse gives 3 warmth a second by day, the train gives more. It lengthens a stop and its sleepers pay for that.
- The searchlight moves the first call by a third. The careful bot leaves before the first call anyway. It helps four people who are slow.
- Pit 4 must not beat the yard in coal for the time it takes. Play it with the bot: if it brings home more than 22 coal in two trips, the face gets three heaps.
- New stops enter the dice of `deal_forks`, so the numbers of all played rounds shift. Run `how_the_bots` and `cars_eat` once at the end and write the new figures into `playtest.md`.

### Lockstep

- The turning light and the fire baskets count seconds as the floodlights in `spots.rs` do. Not the clock of the computer, and not a `Local` that a late joiner lacks.
- Weather is one roll of `run.rng` in `Run::depart`, kept in `Run`. With the filter for `Q` in `still_out_there` these are the only lines part 2 writes in `run.rs`. Every other dice of a stop comes in the fixed order of `spawn_stop`.
- Sights keep their own fork of the dice (`Country.rng`). They stay pictures, so a difference there could never part two worlds. Keep it that way: nothing in a sight may block or be asked by the rules.
- Who sleeps in the glasshouse is decided from `run.hour` when the stop is made, not while it stands, or dusk would wake them at different frames.
- Where a set is walked to choose something (free tiles for the rows of the camp), sort it first, as `visitors.rs` does with `by_place`.

## Least sure

1. **Wheels on full only.** It is the only form of "faster" that keeps the other train coming, but somebody who never opens the regulator feels nothing. If he plays at normal all evening, the answer is to move the start of the hunt, not the notch, and that is a change to `rival.rs` with all its numbers.
2. **Shelves for "wider".** He said wider. I give him room without width. If he wants a larger train to walk through, it is the fifth car, 4 to 6 hours, next round.
