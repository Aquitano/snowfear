# Playtest notes

These notes give away the whole prototype. Play one round first.

## The loop

1. The train stands dead in the snow. The first coal wakes it: lamps, then warmth, then the wheels.
2. At a stop you go out until the cold drives you back, warm up aboard and go out again. E breaks things open blow by blow, and every blow throws out a piece.
3. At home E throws the pieces into blueprints. The workbench comes first, then the gun, the cartridge press and the gun vice. The door to car 2 is a blueprint too.
4. You pick one of two stops at the route table. On the ride you keep the fire going and decide how far to open it.
5. Now and then the other train comes. A horn at 480 m, again at 360 m, the lamp at 240 m. Only then the distance is on the screen. Full fire gets away from it, otherwise it comes alongside for 70 seconds. Its crew jumps over, and so can you. The golden chest stands on its last car. At the coupling you cut that car loose.
6. It has three cars. On the last one stands the driver. Whoever kills him has won the round.

Whoever dies or wins drives the other train in the next round, with the same face and the last gun. Each win makes that train stronger.

## Numbers

| Thing | Value |
| --- | --- |
| Coal at the start | 6 |
| One coal | 15 s of fire at normal. The stove holds 110 s, the better stove 176 s |
| Regulator | Low burns half and drives at 0.55. Full burns 2.3 times as much and drives at 1.9 |
| Boiler at full | Too hot after about 14 s, about to burst after 21 s, bursts after 26 s. It cools in 11 s |
| Burst | Half the fire is gone, the nearest machine turns back into half a blueprint, whoever stands close loses up to 38 warmth |
| Fire at a stop | Burns at 0.4 of the usual |
| Car 2 and 3 | Heating costs 0.2 and lamps 0.12 of the fire each |
| Cold outside | 1.3 of 100 warmth per second, so 77 s. More at night and in a storm. The fur coat takes a quarter off, the ember tin keeps you warm for 25 s |
| Ride at normal | 60 s |
| Bag | 10 pieces, each slows you down a little |
| Door to car 2, car 3 | 8 wood and 6 scrap, 14 wood and 14 scrap |
| Other train | Not before the second stop with a gun, the fourth without. After a meeting it rests for 3 rides, after losing you for 2 |
| Flare | Strangers stay 4.4 tiles away while it burns |

What each thing costs is in `src/train.rs` and `src/learn.rs`. What each creature takes is in `src/strangers.rs`.

## The flare

At the second stop a flare already burns over loose cargo, and three strangers wait around it. They do not step into its light. Three more flares lie there. When it goes out after 75 seconds, they come.

## What can be wrong aboard

After the third stop something always gets in, and later about one time in three. It settles in a tunnel. After the first stop there is always a tunnel, later on about half of the rides, never while the other train is near.

| Kind | What you notice | How to end it |
| --- | --- | --- |
| Copy | One thing too many, or one that is mirrored. It moves late when the train lurches. Using it costs you | Hit it, then fight |
| Fire | The stove burns green and eats twice as much | Hold E at the stove |
| Cold | One of your things is covered in frost and its car is cold | Move it next to the stove |
| Wall | Wet prints that end at a wall | Hold E there, then fight |

- From the third ride on, faces can come to the windows. Hit them before the fourth knock.
- In a tunnel something with your face can stand in the train. It moves only while you look away.
- From the third stop on, a stop can have a queue. They wait until somebody comes too close.
- Car 3 is not empty.

## For testing

2 on the title page starts after four stops with a gun, all benches and two cars open. 3 starts with better weapons on a ride on which the other train is already near.

On the desktop, `SNOWFEAR_LEGACY="1 3 1 4 1 6"` sets what the last round left: version, rounds, wins, face, gun, best level. In the browser it is kept in the local storage of the page.

## What to watch for

- Do they start another round without being asked?
- Do they go back in to warm up and out again, or leave after one trip?
- Do they open the fire to full on purpose, and do they turn it down in time?
- Do they throw a flare at a later stop without being told?
- What do they pin first, and do they open the page of recipes at all?
- Do they run from the other train, or wait for it?
- Do they still shoot or throw anything in by accident?
