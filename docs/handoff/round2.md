# Round 2: heat, cars worth reaching, walls, pace, two players

Asked for by Thomas on 2026-12-25 after playing `dcc8e5f`. `next-round.md` (approved on 2026-12-24) is part of this; where the two differ, this file counts. Several agents build it side by side, so keep to your files and to the shared words below.

## What he said, point by point
1. "Between the stops, oftentimes nothing happens … it is so slow." Make the pace different, "or at least you can skip it easily without a bed".
2. "The left bottom icons are too cramped."
3. "Stands in the train" on the build page "doesn't make any sense". A normal build menu. Parts are crafted at the workbench only: know what you need, go there, make it.
4. "The other things can crawl onto your train if you have no heat left."
5. "You drop all your things when you go in … you can go again and again." He has now said twice that this is weird. "You're dropping heat too little."
6. "Why is there no multiplayer on the main screen?" He built it himself. It was dropped in `ef1357f`.
7. "Moving further behind should be heat related … now it's just again that you put in the materials and then you get a new car … it should be more ingrained."
8. "If you kill the mobs you don't need to move on. You can just stay."
9. "It feels not rewarding to get the new cars. They should have special compartments: the med bay for medical stuff, then your armor and so on. The workbench at the front can only do small things. That would make you like to progress to get the better guns. But then you need to think about what you're heating."
10. "They can shoot through the walls. That should never happen. I also should never be able to shoot through it." The shooting itself is good.
11. "Why are the key binds in the pause menu?"
12. "The sounds of building aren't satisfying enough. They were more satisfying before."
13. "What is my guy saying if he gets hit?"

## Shared words
- The train has 4 cars. `Compartment` in `src/train.rs`: `Living` (car 0), `Infirmary` (1), `Armoury` (2), `Foundry` (3). `Compartment::of(car)`.
- A car is *open* from the start (one can walk in), *won* once its radiator is filled, *warm* while it is won, its heating is on and the stove burns. A station works only in a warm car.
- Only the owner of a file changes its structure. Whoever needs a small thing in a file of somebody else makes the smallest edit there.

## Heat and cars (agent CARS)
- All doors are open. Behind the first car it is colder than outside: car 1 takes 5 warmth a second, car 2 8, car 3 11. Coat and tin count. Rime on the edge of the screen, breath, frost on everything.
- Each cold car shows from its doorway what one gets there: its station under ice, lit, and one or two crates with coal among them. A dash for one crate is meant.
- A radiator hangs there already, under ice. It is filled like a blueprint, over several dashes. Full: the ice breaks with a bang, the car thaws, its station is there. Nothing can be built in a cold car.
- Each heated car costs 0.3 of the fire, lamps included, on one switch at its door. Off, it freezes again within a minute, and its station stands still until it is warm again. Heating everything all the time must not be affordable before the Foundry's better boiler.
- What each car gives:
  - Living: stove, workbench. Small things: bar, first gun, flares, bandage.
  - Infirmary: a sickbed that closes wounds and gives warmth fast, ember tin, a second life once per ride (what `Perk::Heart` does today may move here).
  - Armoury: press and gun vice, scattergun, longarm, parts, the padded coat as armour.
  - Foundry: organ gun, watchdog, better boiler. What waits in the last car today waits here.
- Prices rise from car to car. The next car is what the player wants next, so the ticket in the corner points there when nothing else is laid out.

## Making things (agent CARS)
- E opens BUILD: only what one puts up oneself (workbench, chairs, found things …). No weapons, no parts, no list of what stands in the train.
- E with the pointer on a thing of one's own lifts it to move it, and the prompt says so.
- A click on a station opens the page of that station with only its own recipes. What another station makes is not shown there.

## Stops (agent STOPS)
- The bag keeps its things aboard. One empties it at the store crate by the side door, holding the left button: piece after piece flies in, each with a sound. What is in the bag can also be thrown straight into the stove or a blueprint.
- Trips have a price: the open takes 1.8 warmth a second instead of 1.3, and the fire burns 0.45 instead of 0.2 at a stop.
- Who stays gets visitors, as in `next-round.md` point 2 and its review. Heat holds them off: with a good fire they keep to the edge of the light for the full time, with a low one they come in half of it, with none at once. Killing them does not end it, more come until the train rolls.
- The lever for driving off at once and burning the furniture without coal, as in `next-round.md` points 3 and 4 with their review. No scraping of coal dust any more.

## Rides (agent STOPS)
- A ride at normal takes 35 seconds instead of 60, the first one 15.
- Rest: at the route table under way, no bed needed. Time runs eight times as fast until the stop, and stops doing so the moment something happens (horn, window, knock, fire under 10 s). It uses the same coal as waiting. With two both have to rest.
- Dashes into the cold cars are what one does on a ride, so nothing on a ride may make them impossible.

## Walls (agent WALLS)
- No shot, of anybody, goes through a wall: the sides, ends and bulkheads of both trains, ruins, trucks. Doors that are open and the open sides between two trains beside each other let them through. Same for the bar and for what bites.
- Nobody aims at somebody they cannot see. The crew comes over or moves to where it can see.
- The fight must stay as hard as it was (see the table in `docs/playtest.md`).

## Interface (agent PAGES)
- Pause: keep going, controls, sound, give up. The keys are on their own page behind "controls". Giving up asks once more and ends on the last page like every round.
- The corner at the bottom left gets room. Warmth is the most readable thing on the screen.
- The title shows Begin, With a friend, Sound. The two test starts stay as keys and are not written there.
- Fire and way as pictures first, seconds only where they decide something, one meaning for one number.
- After the opening the stove shows by itself that it is the thing to use.

## Sounds (agent SOUND)
- Building as in `3bb733e` (proto/wild-fable), which he liked best: each piece a note higher, at the end the chord, louder than today, under the recordings.
- The voice when hurt is a short breath through the teeth or a grunt, never a word.
- Emptying the bag, the radiator that fills, the ice that breaks.

## Two players (agent FRIEND)
- As it was in `5991d6d` with `docs/coop.md`: each their own computer, only keys go over the line, both worlds stay the same. Adapted to the game of today, with mouse and aiming on the line too.
- Comes last into the common branch, and adapts to what the others have done.

## Rules for everybody
- Everything runs in the `Step` schedule, reads `Controls` and draws lots from `Run::rng`. No result may depend on the order of a query (`by_place`) or on the player at this computer. The game for two needs that.
- No new materials. Few words, plain ones. No spoilers in what Thomas reads.

# After the design review (Fable, 2026-12-25)
Where this differs from the text above, this counts.

## Heat and coal
- Fire at a stop burns 0.3. The round starts with 8 coal. A car costs 0.3 of the fire, 0.15 once the Foundry's better boiler is built. A car thaws in 20 seconds and freezes in 40.
- Radiators take their pieces from the stores like every blueprint, one piece every 0.4 s, and hang 5 tiles from the door. Warmth is the only limit. Prices, wood and scrap together: 14, 20, 36.
- The switches of all cars are on one board beside the stove, one lamp each: won or not, warm or cold.
- **Heat is the defence.** Visitors climb in through won cars that are cold and break the station there first. Cars that are not won yet are sealed by the ice. With all won cars warm they have to come through the side door or the windows of the first car, later and fewer.
- Breaking the ice hands over one finished thing at once: Infirmary the ember tin, Armoury the padded coat (it takes the place of the fur coat), Foundry the better boiler's drawing. The tin makes the second radiator easier, the coat the third.
- Every cold car shows its prize from the doorway, lit. Once the Infirmary is won one sees the Armoury's light behind it.
- Names in the code: `Run::is_heated(car)` stays and means warm; `cars_open` stays and means the number of cars that are won.

## Stations
- Living, workbench: first gun, bar, flares, rivets (1 scrap for 3 rounds), chairs and the like. No bandage; a wound is burned shut at the stove as today.
- Infirmary, sickbed: closes a wound, warms fast. A second life, once per stop, only while the car is warm.
- Armoury: press (1 scrap for 8), gun vice, scattergun whose drawing lies on the vice and no longer in the first locker, longarm, parts.
- Foundry: organ gun, watchdog, better boiler.

## Stops
- The open takes 1.6 warmth a second. What later stops add on top is capped at twice.
- Store crate just inside the side door, a piece every 0.12 s. What ends "again and again" is the clock of the visitors: two trips fit before the first call, the third is a bet.
- Fire out: that clock runs three times as fast. The chimney shows from outside how the fire is doing.
- The lever costs 5 coal, or all there is, and then the ride goes at low. The stop is not chosen.
- Pages do not stop that clock (two players), only pause does.

## Rides
- The first ride takes 25 s. The horn comes on the third ride, not the second, so the second is free for the first dash.
- Rest only when the fire reaches the stop, and the prompt says so if not. No window flies open during a rest. Rest is never refused because of something hidden aboard. The first harm wakes.
