# Playtest notes

These notes give away the whole prototype. Play one round first.

## The loop

One train follows you. It is the clock, the enemy and the reward. The number at the top is how many seconds it is behind.

1. At a stop the number counts down in real time. Coal, wood and scrap lie outside, and everything is opened by hitting it.
2. On the way you throw coal into the stove by hand. A steady fire makes the number grow. A white fire makes it grow fast and eats twice as much. A dying one lets it shrink.
3. When the number reaches zero on the way, or when you blow the whistle at the route table, the other train pulls up beside you for 70 seconds. Its crew jumps over. You can jump over too. Its chests hold drawings, rounds and scrap. At the far end is the coupling of its last car.
4. It starts with three cars. When only one is left, the driver stands on it. Whoever kills him has won the round.
5. Everything that falls drops embers. Enough embers are a level, and a level is one card out of three.

Whoever dies, is carried off or wins drives the train behind in the next round, with the same face and the last gun. Each win makes that train stronger.

## Numbers

| Thing | Value |
| --- | --- |
| Gap at the start, and after a meeting | 115 s, 80 s less 6 for each earlier meeting |
| Ride | 42 s, the first one 17 s |
| Heat for one coal | 15 of 100. White from 72, steady from 28 |
| Bag | 10 pieces, each costs 0.085 tiles per second |
| Meeting | 70 s, the last one 150 s |
| Car 2, car 3 | 8 wood and 6 scrap, 14 wood and 14 scrap |

What each thing costs is in `src/train.rs` and `src/learn.rs`. What each creature takes is in `src/strangers.rs`.

## What can be wrong aboard

After the second stop something always gets in, and later half of the time. It settles in the tunnel.

| Kind | What you notice | How to end it |
| --- | --- | --- |
| Copy | One thing too many, or one that is mirrored. It moves late when the train lurches. Using it costs you | Hit it, or hold a flare to it, then fight |
| Fire | The stove burns green and eats twice as much | Hold E at the stove |
| Cold | One of your things is covered in frost and its car is cold | Move it next to the stove |
| Wall | Wet prints that end at a wall | Hold E there, then fight |

- From the second ride on, faces can come to the windows. Hit them before the third knock.
- Something with your face can stand in the train. It moves only while you look away. The ticket in the corner lies while it is there.
- From the third stop on, a stop can have a queue. They wait until somebody comes too close or the storm begins.
- Car 3 is not empty.
- When the other train reaches the stop where you stand, it does not leave again until you do.

## For testing

2 on the title page starts after four stops with a gun, all benches and two cars left to cut. 3 starts right before the driver.

On the desktop, `SNOWFEAR_LEGACY="1 3 1 4 1 6"` sets what the last round left: version, rounds, wins, face, gun, best level. In the browser it is kept in the local storage of the page.

## What to watch for

- Do they start another round without being asked?
- Do they leave with coal still lying there because of the number?
- Do they ever blow the whistle on purpose?
- Do they jump over in the first meeting, or only later?
- What do they build first?
- Do they notice who drives the train in the second round?
