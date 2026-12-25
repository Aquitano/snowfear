# Playtest notes

These notes give away the whole prototype. Play one round first.

## The loop

1. In the night the other train thunders past, and its wind tears the fire out of the stove. That takes 12 seconds, once for each time the page is loaded, and ESC jumps to its end. Then the train stands dead in the dark. The first coal wakes it: lamps, then warmth, then the wheels. It rolls out into the morning.
2. At a stop you go out until the cold drives you back, warm up aboard and go out again. The left button breaks things open blow by blow, and every blow throws out a piece.
3. At home the bag empties itself into the stores. E opens the page with everything there is to make. A click on a machine hangs it on the pointer, a click on a weapon or part lays its blueprint on the bench. Holding the left button on a blueprint throws the pieces in. The workbench comes first, then the gun, the cartridge press and the gun vice. The door to car 2 is a blueprint too.
4. You pick one of two stops at the route table. On the ride you keep the fire going, shut the windows that the wind throws open, and decide how far to open the regulator.
5. On the second ride a horn sounds once, far away, and nothing comes. Later the other train does. A horn at 480 m, again at 360 m, the lamp at 240 m. Only then a strip at the top shows how close it is. Full fire gets away from it, otherwise it comes alongside for 70 seconds. Its crew jumps over, and so can you. The golden chest stands on its last car. At the coupling you cut that car loose.
6. It has three cars. On the last one stands the driver. Whoever kills him has won the round.

Whoever dies or wins drives the other train in the next round, with the same face and the last gun. Each win makes that train stronger.

## Numbers

| Thing | Value |
| --- | --- |
| Coal at the start | 6 |
| One coal | 15 s of fire at normal, one wood 5 s. The stove holds 50 s, the better stove 110 s |
| Coal dust | The first scraping takes 2.2 s and gives one coal. Each further one takes twice as long, at most 12 s, until real coal comes aboard |
| Regulator | Low burns half and drives at 0.55. Full burns 2.3 times as much and drives at 1.9 |
| Boiler at full | Too hot after about 14 s, about to burst after 21 s, bursts after 26 s. It cools in 11 s |
| Burst | Half the fire is gone, the nearest machine turns back into half a blueprint, whoever stands close loses up to 38 warmth |
| Fire at a stop | Burns at 0.2 of the usual, so a full stove lasts 250 s |
| Open window | Twice on a ride without the other train, after about 18 and 38 s. The fire burns twice as fast until somebody holds the left button there for 0.8 s |
| Car 2 and 3 | Heating costs 0.2 and lamps 0.12 of the fire each |
| Cold outside | 1.3 of 100 warmth per second, so 77 s. More at night and in a storm. The fur coat takes a quarter off, the ember tin halves it for the first 25 s |
| Colder country | The first three stops are gentle. From the fourth on the open takes 1.3 times as much, 0.3 more with each stop and up to 0.3 more in the wind of a place, at most three times. Warming up takes longer by the same factor. The route page and the plate at a stop show it in degrees |
| Crowd | From the fourth stop on, a budget of 7 plus 5 for each hard stop, at most 34, spent on one of five mixtures. The brute can come from the fifth |
| Noise | After 25 s outside at a hard stop, and every 15 s after that, a few more come with a roar, always from outside the picture. Where there is no such place, none come that time. Time aboard does not count |
| Loot at a hard stop | Within 9 tiles of the door a third is left. Further than 14 tiles there are up to 3 pieces more. Lockers stay whole |
| Second gun | The drawing for the scattergun or the longarm lies in the nearest locker of the first stop. At each hard stop the furthest locker has another one |
| Ride at normal | 60 s, the first one about 20 s |
| Day | Starts at 9:00. The clock waits before 16:24 until the second stop is over. Dusk at 16:12, night at 17:24, sunrise at 7:48. Rides pass twice as fast at night |
| First creature | Warns for 0.7 s at the first stop and steps back after a hit |
| Brute | Lifts its hammer for 0.75 s. Before a charge it no longer turns in the last 0.45 s, and it hits what is within 0.95 tiles of its way. Whoever steps back from a blow is not charged |
| Kill | What it is worth jumps out 0.33 s after the last blow at the latest |
| Other train alongside | The fire burns as at a stop, and the stove gives next to no warmth back |
| Its crew | One shooter among the first, then 3 waves, 8 s apart, and one more for each rank. It leaves early only after the last of them. Three of four who jump over go for the watchdog, a machine or the stove. A machine breaks after three blows, a blow against the stove costs 9 s of fire. Whoever is hit while at it turns to you |
| First meeting | With the scattergun and one watchdog a played bot kept about half of its warmth on average and lost one machine or had one damaged. Single rounds lay anywhere between death and no loss. Whoever stands still dies |
| Harm in a meeting | A simpler bot that cannot die loses 109 warmth to the crew in the first meeting and 458 in the second (119 and 453 before shots stopped at walls), with 48 rounds each. `cargo test how_hard -- --ignored --nocapture` prints it again |
| Walls | No shot, blow or bite goes through the side, the ends and the walls between the cars, ruins or trucks. Open are the doors between the cars, the side door at a stop, and the sides of two cars beside each other. The other train has only a floor and chains, so nothing stops a shot there but its engine. Whoever of its crew cannot see you moves along or jumps over, only the driver stays |
| Scattergun | All of its force up to 2 tiles, a fifth from 4 tiles on. Loading takes 1.9 s for two shots |
| Watchdog | Sees 8 tiles, only in the half it faces. Dots on the floor show it while you place it, R turns it. Every shot is one of your rounds |
| Bag | 10 pieces. The plate beside the warmth says when they slow you down |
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
| Copy | One thing too many, or one that is mirrored. It moves late when the train lurches. Using it costs you | Strike it with the right button, then fight |
| Fire | The stove burns green and eats twice as much | Hold the left button at the stove |
| Cold | The warmth ticks down beside a burning stove, two at a time and with a sound. You see your breath in that car only. Frost grows on the floor around one of your things | Move it next to the stove |
| Wall | Wet prints that end at a wall | Hold the left button there, then fight |

- From the third ride on, faces can come to the windows. Hit them before the fourth knock.
- In a tunnel something with your face can stand in the train. It moves only while you look away.
- From the third stop on, a stop can have a queue. They wait until somebody comes too close.
- Car 3 is not empty. What waits there stands still for the first 3 seconds while somebody looks at it.

## For testing

2 on the title page starts after four stops with a gun, all benches and two cars open. 3 starts with better weapons on a ride on which the other train is already near.

On the desktop, `SNOWFEAR_LEGACY="1 3 1 4 1 6"` sets what the last round left: version, rounds, wins, face, gun, best level. In the browser it is kept in the local storage of the page.

## What to watch for

- Do they start another round without being asked?
- Do they go back in to warm up and out again, or leave after one trip?
- Do they open the fire to full on purpose, and do they turn it down in time?
- Do they throw a flare at a later stop without being told?
- What do they lay out first, and do they find out alone how to put up what they have found?
- Do they ever fire a shot when they wanted to work, or the other way round?
- Do they shut the window, or do they shovel against it?
- Do they run from the other train, or wait for it?
- Do they still shoot or throw anything in by accident?
