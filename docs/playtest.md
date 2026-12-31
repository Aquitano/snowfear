# Playtest notes

These notes give away the whole prototype. Play one round first.

## The loop

1. In the night the other train thunders past, and its wind tears the fire out of the stove. That takes 12 seconds, once for each time the page is loaded, and ESC jumps to its end. Then the train stands dead in the dark. The first coal wakes it: lamps, then warmth, then the wheels. It rolls out into the morning.
2. At a stop, walk through the striped sill, dash over it or tap Space at the door. You go out until the cold drives you back, warm up aboard and go out again. E breaks things open blow by blow, and every blow throws out a piece.
3. The bag keeps its things aboard. Holding E on the crate beside the side door empties it piece by piece. What is in it can also go straight into the stove or a blueprint, and is used before the stores. Q opens BUILD, with only what one puts up with one's own hands: workbench, stool, table, and what one has found. Q with the pointer on such a thing lifts it to put it somewhere else. E on a station opens the page of that station with only its own recipes, and E or a click there lays the thing out on it. Holding E throws the pieces in. The workbench comes first, then the first gun.
4. All doors in the train stand open. Behind the first car it is colder than outside. One runs in for a crate of coal, or to fill the radiator on the far wall, and back to the stove. Once a radiator is full the ice breaks, the car thaws and hands over its prize, and from then on it eats a part of the fire until it is switched off at the board beside the stove. See "The four cars". What stands in it is yours then: carry it with Q, turn it with R, or break it up with the bar.
5. You pick one of the ways at the route table. See "The way through the lands". On the ride you keep the fire going, shut the window that the wind throws open, and decide how far to open the regulator. Holding E on the route table under way rests until the stop, eight times as fast. It ends by itself when the fire has 8 s left, and with anything that happens.
6. On the third ride a horn sounds once, far away, and nothing comes. Later the other train does. A horn at 480 m, again at 360 m, the lamp at 240 m. Only then a strip at the top shows how close it is. Full fire gets away from it, otherwise it comes alongside for 70 seconds. Once it is alongside, full fire still gets away only when everybody is aboard the home train. Its crew jumps over, and so can you. The golden chest stands on its last car. At the coupling you cut that car loose. This is an optional jackpot fight: drive at full fire to escape, or risk the meeting for the chest.
7. It has three cars. On the last one stands the driver. Killing him does not end the round, but the golden chest may hold the best gun or part you do not have yet. It can meet you again later.
8. After three stops, one more way leads to the Nuclear facility. Take the core from the pit and its guardian wakes. Kill the guardian to win the round and bring the Organ gun home for everybody. The facility is the deliberate end; the other train is the repeatable risk and reward.

Whoever dies or wins drives the other train in the next round, with the same face and the last gun. Each win makes that train stronger.

### Legacy

After a death or victory, the crew keeps every skill rank picked during the round, up to each skill's usual limit. Earn at least one ember or leave a stop first. After eight departures, choose Retire on the pause page to bank the same rewards while still alive. In co-op the host can retire the whole crew. Giving up earlier and practice starts earn nothing. Each retry starts at level one with the skills packed on the title page. Recipes, supplies and equipment belong to the round.

The first slot is free. The next four open at 8, 22, 42 and 68 marks. Each departure and level gained by the leading player earns one mark, each branch boss adds three and taking the core adds five. An early death with an ember still earns one mark. New skills fill empty slots automatically. Under Legacy, select a skill to pack a rank, then select it again when full to clear its ranks.

At level L, the next level costs L × (L + 4) embers. The first four cost 5, 12, 21 and 32. Each player can use ten skill ranks in a run, counting starting skills, level-ups and car rewards together. Further levels still count toward marks. Only players with empty starting slots get the free card on a retry.

### Weapon upgrades

Legacy, Weapons spends marks on the crowbar and on every gun somebody has had in a round. The three upgrades of a weapon cost 5, 12 and 20 marks, and the last one also takes a heart. Each adds a fifth to its harm and changes how it plays. They stay for good, and a gun has them whenever it is made again. `src/legacy/rack.rs` has the list.

These marks are counted apart from the ones for skill slots. A round pays the same number, one more for each stop past the fifth, two more for each branch boss and five more for taking the core. Each branch boss gives one heart and the core gives two. A save from before the upgrades may spend the marks it has earned so far.

Whoever beats a boss may set off into a deeper cold, up to five steps. Each step makes enemies a quarter tougher and their blows 15% harder, and a round pays half as many marks again. Beating a boss in the deepest open one opens the next. In a crew the host's choice counts.

Enemies get tougher with every stop, and by a fifth for each friend. Bosses have a fixed extra, which two upgrades make up for. The last one has more.

`RACK=3 COLD=2 STOPS=16 cargo test how_the_bots_fare -- --ignored --nocapture` shows how far careful bots get with all upgrades in the second cold.

In co-op everyone picks their own starting skills under Legacy in the lobby. The host starts the train. Each player takes the crew's new cards and marks home to their own save. Skills brought aboard stay with their owner.

`cargo test how_veterans -- --ignored --nocapture` compares empty slots with five starting ranks on the same two routes for solo players and crews of two to four. Both use the same rival. Each round runs for up to 65 minutes.

`cargo test how_retries -- --ignored --nocapture` plays two 65-minute sessions per crew size, solo through four players. The bots choose from the cards dealt and set off on a new route after each death. Every retry with saved skills gets a control run on the same seed with empty starting slots. Only the equipped run counts toward the session clock. The host ends the last round at the cutoff. The report shows time, stops, levels, falls, enemy damage per player, kills, marks and equipped ranks.

## The four cars

| Car | Cold, warmth a second | Its radiator takes | Comes out of the ice | What works there while it is warm |
| --- | --- | --- | --- | --- |
| Living car | - | - | - | Stove. Workbench: first gun, sharp bar, flares, rivets (1 scrap for 3 rounds) |
| Infirmary | 5 | 8 wood, 6 scrap | Ember tin | Sickbed: closes a wound in 1.2 s and gives 18 warmth a second on top. Whoever is killed gets up on it with half of their warmth, once per stop. Somebody who falls outside loses the bag. The cold is not cheated that way |
| Armoury | 8 | 10 wood, 12 scrap | Padded coat | Gun vice: scattergun, longarm, parts. Press: 1 scrap for 8 rounds |
| Foundry | 11 | 14 wood, 26 scrap | Drawing of the better boiler | Forge: organ gun, watchdog, better boiler |

- Each cold car shows from its doorway what one gets there: its station under the ice, its prize under a lamp of its own colour, two crates with coal.
- The cars are won one after the other, since the heat comes through the one before. One can walk into all of them from the beginning.
- A radiator hangs five tiles behind the door and takes a piece every 0.4 s out of the stores. So the first one costs about 45 warmth in one go, the second one about 96 without the tin, and nobody fills the third one in one go without tin and coat.
- With the bang two thirds of the ice are left. The radiator warms whoever stands beside it at once, the car itself after about 13 s.
- A car that is switched on costs 0.2 of the fire with its lamps, with the better boiler 0.1. With the pointer on its switch the board says that in pieces of coal for a ride: 0.5 at the normal notch, half of it with the better boiler. It thaws in 20 s and freezes in 40 s. A station stands still from the moment its car is switched off or the fire goes out, and until the last ice is gone. It says why.
- Nothing can be put up in a cold car.
- In the Foundry something stands in the ice against the far wall, right beside the radiator one has to fill, and one sees it from the door. The bang wakes it. It stands still for 3 more seconds, because whoever has just filled the radiator has their back to it. A blow wakes it at once.
- The ticket in the corner shows the next car whenever nothing is laid out.

## Numbers

| Thing | Value |
| --- | --- |
| Coal at the start | 12 in the Works, 6 to 14 [depending on the land](#the-way-through-the-lands) |
| One coal | 15 s of fire at normal, one wood 5 s. The stove holds 50 s, with the better boiler 110 s |
| No coal | The boards under each window burn: 2 blows with the right button, 2 wood. What stands in the train takes 3 blows and gives all its wood and half its scrap. What is bolted down leaves its frame and can be filled again. The first time the stores run dry he says "No coal. Everything in here burns." What burns glows when less than 15 s of fuel are left |
| Regulator | Low burns half and drives at 0.55. Full burns 2.3 times as much and drives at 1.9 |
| Boiler at full | Too hot after about 14 s, about to burst after 21 s, bursts after 26 s. It cools in 11 s |
| Burst | Half the fire is gone, the nearest machine turns back into half a blueprint, whoever stands close loses up to 38 warmth |
| Fire at a stop | Burns at 0.3 of the usual, so a full stove lasts 167 s, and 139 s with one warm car |
| Open window | Once on a ride, from the third one on, about 11 s after leaving, or behind the tunnel if there is one. Never while something else is going on or somebody rests. The fire burns twice as fast until somebody holds E there for 0.8 s |
| Cold outside | 1.6 of 100 warmth per second, so 62 s. More at night and in a storm. Large letters warn at 35 and at 15 of 100, once for each fall below them. The padded coat takes a third off, and a fifth of every blow. The ember tin halves it for 25 s, also in the cold cars, and fills up in any warm car |
| Colder country | The first three stops are gentle. From the fourth on, add 0.36 per stop, then apply local wind and terrain up to a total of 2.5 times the base rate. Warming up takes longer by the same factor. The route page and the plate at a stop show it in degrees |
| Boss health | Each extra player adds 35% of base health. The eight land bosses keep their own solo health throughout the route. The facility guardian gains its whole base health per extra player and 15% per level of the strongest player, up to level six. Each distinct land boss defeated cuts the guardian's total health by 10%, up to 50%. The rival driver gains 30% per win, up to six wins. Rival wave rank also caps at six |
| Boss bar | At the lower edge while somebody stands outside within 20 tiles of a boss that fights, and 2 s longer. The pale part is what the last hits took, and the thin lines are where its next phases begin |
| Crowd | From the fourth stop on, a budget of 7 plus 5 for each hard stop, at most 34, spent on one of five mixtures. The brute can come from the fifth. Each extra player adds 2 plus the number of departures, up to 17. Shooters and brutes join these reinforcements after eight departures |
| Loot at a hard stop | Within 9 tiles of the door a third is left. Further than 14 tiles there are up to 3 pieces more. Lockers keep all of it, and are gone once they are empty |
| Second gun | The scattergun can be made as soon as the Armoury is won. The drawing of the longarm lies in the furthest locker of the first hard stop |
| Ride at normal | 35 s and a little for pulling away, the first one about 25 s from the first coal |
| Lever | On its own stand at the open side, in front of the route table, held for 0.7 s. It takes 5 coal or all there is, half of their heat reaches the fire, the ride goes at low, and the stop is one of the poorer ones |
| Day | Starts at 9:00. The clock waits before 16:24 until the second stop is over. Dusk at 16:12, night at 17:24, sunrise at 7:48. Rides pass twice as fast at night |
| First creature | Warns for 0.7 s at the first stop and steps back after a hit |
| The gap | Whoever comes close raises an arm. In the last 0.3 s before the blow the arm goes all the way up, the body turns a little red and one hears it. A fresh click with the bar then hits twice as hard and throws them off their feet. A held button never does. A blow that comes earlier in the warning braces them, and that warning opens no gap. Those who leap can be hit in the air. Bosses have openings of their own |
| Guns in the gap | A fresh click with a gun counts there as well: it throws them down and does 2.5 times the damage, and so does every shot at whoever is off balance after that or after a miss. All other shots do 0.6 and stop nobody, and one in the earlier part of the warning braces them. None of this is true for bosses, the driver, the double, the drifter, the burrower, the ballista and the skimmer, or for shots of the watchdog. What counts is when the shot lands |
| Walking with a gun | At 0.6 of the usual speed for 0.25 s after a shot, and back at all of it after 0.4 s. A dash is as fast as ever |
| Aside | In those 0.3 s nobody turns any more, and a blow only meets who is ahead of it, so one step aside is enough. After a miss they aim the next one at where you are walking |
| A crowd | At most two strike at the same person at once. The others go around to their back. Shooters and those with a move of their own do not count |
| Against a gun | Out in the snow the light ones walk to where somebody with a gun in hand will be in up to 0.4 s, and those who do not leap anyway lunge up to 1.2 tiles with the last 0.3 s of their warning. Backing off is not enough, a step aside is |
| Hopping aside | From the first hard stop on, a light one that has just been hit with the bar hops aside from the next blow within 1.5 s. It cannot do that while it winds up |
| Dash | 1.7 tiles in 0.17 s, ready again after 1.1 s. It waits until 0.12 s after a click with the bar, and nobody strikes or shoots during it |
| Aiming | From above, a faint line runs around the body the pointer means: grey while it is too far, a little red as soon as the bar or the loaded gun reaches it |
| Brute | Lifts its hammer for 0.75 s. Before a charge it no longer turns in the last 0.45 s, and it hits what is within 0.95 tiles of its way. Whoever steps back from a blow is not charged |
| Kill | What it is worth jumps out 0.33 s after the last blow at the latest |
| Other train alongside | The fire burns as at a stop, and the stove gives next to no warmth back |
| Its crew | One shooter among the first, then 3 waves, 8 s apart, and one more for each rank. It leaves early only after the last of them. Three of four who jump over go for the watchdog, a machine or the stove, but only for what stands in the car you are in. A machine breaks after three blows, a blow against the stove costs 9 s of fire. Whoever is hit while at it turns to you |
| First meeting | With the scattergun and one watchdog a played bot kept about half of its warmth on average and lost one machine or had one damaged. Single rounds lay anywhere between death and no loss. Whoever stands still dies |
| Harm in a meeting | A simpler bot that cannot die loses 88 warmth to the crew in the first meeting and 354 in the second, with the padded coat on, and one machine in seven meetings. 48 rounds each. `cargo test how_hard -- --ignored --nocapture` prints it again |
| Walls | No shot, blow or bite goes through the side, the ends and the walls between the cars, ruins or trucks. Open are the doors between the cars, the side door at a stop, and the sides of two cars beside each other. The other train has only a floor and chains, so nothing stops a shot there but its engine. Whoever of its crew cannot see you moves along or jumps over, only the driver stays |
| Scattergun | All of its force up to 2 tiles, a fifth from 4 tiles on. Loading takes 1.9 s for two shots |
| Watchdog | Sees 8 tiles, only in the half it faces. Dots on the floor show it while you place it, R turns it. Every shot is one of the rounds of whoever placed it, and in the Works it is as loud as one of yours |
| Bag | 10 pieces. The plate beside the warmth says when they slow you down. The crate takes one every 0.12 s |
| Prices | Scattergun 6 wood, 10 scrap. Longarm 8 and 12. Organ gun 8 and 26. Better boiler 6 and 18. Watchdog 4 and 16 |
| Other train | Only heard on the third ride. It comes from the fourth ride on with a gun, from the fifth without. From its first horn to the moment it is alongside pass about 18 s. After a meeting it rests for 3 rides, after losing you for 2 |
| Flare | Strangers stay 4.4 tiles away while it burns |

What each thing costs is in `src/train.rs` and `src/learn.rs`. What each creature takes is in `src/strangers.rs`.

## What makes the train better

Three places on the train take wood and scrap like a radiator does, each of them twice. What comes next is drawn there in blue and grows from below with every piece, out of the bag and the stores of everybody. With the last one all of it finds its place along the train, one piece after the other.

| | Where | First | Then |
| --- | --- | --- | --- |
| Wheels | The driving wheels of the engine, from the platform, only while the train stands | 6 wood, 14 scrap: full drives at 2.2 | 8 wood, 24 scrap: at 2.5 |
| Bars and plates | The third window of the living car | 6 wood, 8 scrap: a window holds 7 knocks and not 4, about 2.5 s more | 4 wood, 16 scrap: a machine breaks after 5 blows and not 3, a blow against the stove costs 5 s of fire and not 9 |
| Shelves | The window beside the crate at the door, then the second window of the Infirmary, once that is won | 8 wood, 2 scrap: a board under each window of the living car | 12 wood, 4 scrap: the same in every car that is won |

- Low and normal drive as before, and it burns what it burns. A ride at full takes 23, 21 and 20 s.
- The wheels take a piece every 0.4 s, because it is work in the cold. The other two get faster like a blueprint.
- A board holds one small thing that was found: radio, cactus, lantern, boots, toy train, tinned pears. It counts as on the floor, and the tile under it stays free.
- Bars bend with the knocks. They do nothing for a won car that is cold: there they still come in at once.

## Visitors

Whoever stays at a stop gets visitors, at the first one too. The clock runs from the moment the train stands, aboard and outside, and stops only for the pause page and the cards.

| Step | When, beside a good fire | What one hears and sees |
| --- | --- | --- |
| Calls | after 200 s at the first stop, then 170, 145, and 120 from the fourth on | Two roars far out |
| Shapes | 15 s later | Two to four of them walk to the edge of the light and look at the door. They come when somebody gets within 5 tiles or hits them |
| Roof | 15 s later | Steps over the first car, dust from the ceiling. From outside one sees who it is |
| Windows | 15 s later | Hands at the windows of the first car. The route table does not answer any more, only the lever does |
| Inside | 15 s later, then a wave every 16 s, each larger than the last | Half of them by the windows, half by the side door. From the sixth wave on a brute can be among them |

- The fire is the clock. A good one is 25 s of fuel at the normal notch. A weaker one, or the low notch, makes it run up to twice as fast, full a quarter slower, no fire three times as fast.
- The pipe beside the side door shows it from outside: a red glow in its mouth and thick white smoke, a weak glow and a thin grey thread, nothing.
- Each blow against a truck or a jammed door brings them 3 s closer. Shots and everything else do not.
- The way in is a won car that is cold. They break the glass there without knocking and take the machine in it apart first. With all won cars warm they have to come through the first one, where a blow at the window sends them back.
- Three of four go for the stove, the watchdog and the machines, the others for you.
- They carry nothing but embers, so nobody lives on them.
- Driving off throws off whoever hangs on outside. Those who are inside stay.
- A train that stands dead between two stops gets them as well, after about 30 s and only through the windows. Not on the first ride.

A bot that works carefully in the first car alone reached five stops in 24 of 28 rounds, in 9 to 12 minutes, and left nearly every stop before the first call. The same bot got 26 of 28 before there were the last three places. Three of the four rounds ended on the frozen lake and one in Camp 12. One that never left the first stop was dead after 502 to 615 s in four of four. A bot goes straight to every heap, so people are slower. `cargo test how_the_bots -- --ignored --nocapture` prints rounds again.

The older bot runs above and in the coal table gave the bot Thick Skin at every lesson. The bots now choose from the cards dealt. Run `cargo test how_the_bands -- --ignored --nocapture` to compare one to four players over eight departures.

## Coal

| Warm cars behind the first | A ride | 100 s at a stop | A full stove lasts on a ride | The careful bot after six stops |
| --- | --- | --- | --- | --- |
| 0 | 2.3 coal | 2.0 | 50 s | Three of six, with 2 to 16 coal left. The others died outside with 7 to 13 coal in the stores |
| 1 | 2.8 | 2.4 | 42 s | Five of six, with 5 to 17 left |
| 2 | 3.3 | 2.8 | 36 s | Four of six, with 1 to 6 left. The others ran out of fuel |
| 3 | 3.7 | 3.2 | 31 s | Two of six, with next to nothing left |
| 3 with the better boiler | 3.0 | 2.6 | 85 s | Not played |

At 0.3 for each car nobody of six got through with two of them.

The bot goes out twice at each stop, takes any way it is offered, never switches a car off, leaves the crates in the cars alone and burns wood only once the fire is out. People can do all of that better. The halt, the cold store and the yard have 10 to 22 coal, Pit 4 has 13 to 30, all of it further than 14 tiles from the door, the glasshouse 3 to 7, the weather post and the timber camp 1 to 4, but the timber camp has more than 100 wood, and three of those are one coal. `cargo test cars_eat -- --ignored --nocapture` prints all of it.

## The way through the lands

"Begin" leads to a page with the six lands. The Works are marked at first, so whoever only presses ENTER begins at Halt 14. The marked one says what it changes for the whole round:

| Land | First stop | Coal, wood, scrap at the start | Each heap has one more | Each heap has one less | Gun |
| --- | --- | --- | --- | --- | --- |
| Woods | Timber camp | 8, 10, 2 | wood | scrap | Scattergun |
| Works | Halt 14 | 12, 2, 4 | coal | wood | Longarm |
| Waste | Weather post | 8, 2, 8 | scrap | wood | Longarm |
| City | Boulevard | 6, 4, 8 | scrap | coal | Scattergun |
| Ice desert | Lost caravan | 14, 4, 2 | coal | scrap | Organ gun |
| Institute | Laboratory | 6, 8, 4 | wood | coal | Organ gun |

- A heap has two or three pieces, a wreck five of scrap. The gun lies ready in the furthest locker from the first hard stop on, one for each who does not have it, until all of them do. The golden chest prefers it too. The numbers are in `src/start.rs`.
- The train stays in a land for two or three stops, as long as there are new ones. Then two other lands lie ahead, first those nobody has seen. The strip at the route table says "Still Woods", "On to: City" or "Woods boss".
- The lever goes where it wants, also into another land.
- The route table is a model railway with every place on it, and always the same one. Only the ways that are offered are lit. W, A, S, D or the arrows go to the nearest place in that direction, 1 to 4 and the mouse take one at once, E or ENTER sets off. SPACE or the wheel shows the whole table. The places stand in `PLACES` in `src/route_table.rs`: a new stop needs one line there, a model in `src/route_table/paint/models.rs` and a sentence.
- Test whether somebody new finds the keys at once, and whether they read the strip at all before they go.
- Test whether two or three stops feel like staying somewhere, and whether anybody chooses a land for its gun.

## Expeditions

Every ordinary stop has a second district beyond the platform. The service road runs behind the last car. Hold G for the map. The gold square moves from the control to the case, and the controls keep working when you put the map away. Time passes while you read. The [field guide](expeditions.md) lists the tools, local hazards and shortcuts.

- Ship a bag and watch for the post to light when the load arrives.
- Visit a land twice. A second case should still give three embers, ammunition, a flare and coal. Its tool appears only once in the collection. The cases in the City and the Institute never hold a tool.
- Open a case with two players at once. There is one supply drop. Both can use the tool separately with C. X changes only your own selection.
- Spend a charge, board, step out and try again. You have to wait for the next stop.
- In the solo tour, press U after arriving at a regular stop. Press Q away from the furniture, move between rows with W and S, then across the four wall patterns with A and D. Put one between two windows and finish it with E. Make sure the doorway stays clear.
- Move the drying rack and brine coils to a different warm car. Recovery and the slowing effect should move with them. A cold car should leave them dark.
- Enter the car with an empty flare pouch. You get one flare. Moving the rack should not give the same person a second one.
- Watch the sweeps at the signal works, mooring field, Lux and polar lens. Pause for a few seconds. There should be no jump on resuming. In a group, everyone should see the skater at the same point on the strip.
- Aim a flare at each shelter. A flare behind a wall should leave the burner dark. Two people lighting the same burner should find a single ember between them. The fire stays lit even when you walk away and return.
- Switch to first person with V, open the pack and return to the game. The mouse should move freely over the pack. In a browser, clicking to look again should leave your ammunition untouched.
- Walk through the yellow stripes in both directions. Try the outside edges while hauling the core and while the dash is cooling down. A shut door, a moving train and a solid object on the landing should all prevent crossing.

## Stops with something of their own

Within a land the route table offers places nobody has been to in this round as long as there are any.

| Stop | What it has | How one plays with it | Off the way |
| --- | --- | --- | --- |
| Signal box | Hardly any daylight. A switch in the relay room lights four floodlights for 42 s | Nobody goes into that light, but everybody has seen it and waits at its edge. The lamps go out one after the other, the furthest from the track first. After that the switch works again | A hut in the far corner, outside the light |
| Frozen lake | A ship in the ice, open on the side of the lake and with a stuck door at the other end | The ice carries 5 things in the bag. With more it cracks, and a full bag gets over once without a stop. Every 12 s on the ice weigh like one thing more, until one stands on something else. A plate under the fire shows how near that is. In the water one loses 24 warmth and 3 things. A hole freezes over in 18 s. The brute breaks in too. The path along the far shore always carries | A locker on the ice behind the hull |
| Dead express | Two cars full of seats, and the luggage in front | Some of the passengers only sleep. Blows one after the other, a dash or a shot wake those who are near. They stir and breathe before that. The door of the luggage car can be broken from outside, which is loud | The guard's van, its door on the far side |
| Pitchwood | A log winch between three cottages | Start the winch. Its rattling draws the hunters away for 20 s, unless someone hits them or gets too close | A locker behind the long house |
| Glasshouse | Two long houses of glass, with a whole roof | While the sun is up it is warm inside, up to 3 a second at noon, and the cold takes nothing. Everybody in there sleeps, as in the express. Whoever arrives after sunset finds a cold shed and all of them awake | The lemon tree in a glazed growing cabinet, at the end of the far house |
| Camp 12 | A watchtower whose lamp still turns | They stand in rows and look at the tower. Its light goes round the yard in 40 s, 8 tiles from the tower, and is at the platform 5 s after arrival. Nobody stays in it: the rows open in front of it and close behind. So one walks along with it | The searchlight, in the hut on the other side of the yard, which the light passes |
| Pit 4 | A gallery into a hill, dark at noon too | A fire basket takes one coal out of the bag and burns for 50 s. It gives light and 5 warmth a second within 2.5 tiles. The first one burns on arrival, for 60 s. The coal lies behind the third | Four heaps at the face, and the pit lamp in a chest |

Each stop where shots, blows and dashes draw visitors has one crawler that hunts by ear. It sleeps until there is noise within 9 tiles: a shot, a dash close by, or a few quick blows against a heap. Then it runs to the noise and from there to each new one, and only goes for whoever is within 2.4 tiles of it. Where the last noise was it stands and breathes, slower and slower, and after 6 s without another it sleeps again on that spot. So one is loud somewhere else first, or walks away without a dash and waits. Whoever hits it is hunted by sight until the next noise. Test that one can lead it away from a heap, and that standing 3 tiles from it in silence is safe.

### Pit 4 and the ice drill

For a quick test, run `mise run play-debug` and press **1** on the title page. For co-op, join the same debug build first. The practice train arrives at Pit 4 with a hot stove, four spare coal and a nailer for everyone. Practice earns no ranks or trophies. Follow the little rails from the platform into the hill. You can still take the lamp and the ordinary coal without touching the red valve.

- Leave the switch blue to send **8 coal** straight to the stores. Press E at the switch to change it to amber and spend the load breaking through the boards instead. Two pieces of coal survive that and lie beside the wreck. You can change your mind until the steam is on.
- Hold E at the red valve. The noise draws two creatures out of the old chambers, and the cart trembles under the steam. The rime jumps off the rails as far as the cart will go, and after 1.5 seconds it sets off, faster and faster. Draw them or any other creatures onto the line. It throws them off the rails. The cart passes safely through friends. The route table and the lever wait for the cart to stop, at most six seconds.
- If you broke the boards, go through and hold E at the drill to fit it to the engine for this round. On another visit the cart can still deliver coal.
- Set off at the route table. On the next ride without a chase, the ice warning wakes anyone resting. Use E on the regulator beside the route table to reach **Full** before the countdown ends. Breaking through saves 8 seconds of track at normal speed and gives the crew **4 scrap**. Two rides pass before another chance. Go round at low or normal and only one ride passes before the drill is ready again.

Try both routes with a short coal supply. Does anyone risk the drill when the fire is low? With two people, stand near the rails while a friend opens the valve. Draw the two creatures onto the line as soon as they come. The frozen miners are dead and stay where they are, until something hits them.

### What lies at one stop only

| Thing | Where | What it does |
| --- | --- | --- |
| Lemon tree | Glasshouse | Stands in a car that is won, and holds 10 warmth for everybody, where other found things hold 4 |
| Searchlight | Camp 12 | Lights up the platform in front of its car at every stop. They keep 2.6 tiles away from there until the first call, and the first call comes 1.3 times as late |
| Pit lamp | Pit 4 | Everybody carries a wider and brighter light from then on. Nothing else changes |

Whoever has the thing already finds one scrap there. The first call comes 1.5 times as late at the pit, and at the glasshouse for whoever arrives while the sun is up.

## The country on the way

- Each stop lies in one of six lands, and the ride shows the one it leads to: woods, works, waste, city, ice desert or institute. It begins some seconds after leaving, behind what one can already see. The ground of the ride and of the stop goes with it: earth and needles under the trees, soot beside the works, ripples of wind in the waste.
- It is settled on leaving how much it snows on the ride and at the stop behind it: mostly not at all, 3 times in 10 a little, and from the fourth stop on 1 time in 10 a lot. A place with wind never has a clear sky from then on. That is only a picture and takes no warmth.

## The flare

At the second stop a flare already burns over loose cargo, and three strangers wait around it. They do not step into its light. Three more flares lie there. When it goes out after 75 seconds, they come.

## What can be wrong aboard

After the third stop something always gets in, and later about one time in three. It settles in a tunnel. Until the first tunnel of the round, a quiet ride after a stop is sure to have one unless the drill is ready. After the first tunnel the chance is 55%. An ice ridge takes the place of a tunnel when the drill is ready.

| Kind | What you notice | How to end it |
| --- | --- | --- |
| Copy | One thing too many, or one that is mirrored. It moves late when the train lurches. Keep the pointer on it from within two tiles, and after about a second the line around it slips to the side, again every 2.8 s. Using it costs you | Strike it with the right button, then fight |
| Fire | The stove burns green and eats twice as much | Hold E at the stove |
| Cold | The warmth ticks down beside a burning stove, two at a time and with a sound. You see your breath in that car only. Frost grows on the floor around one of your things and gleams every 3.6 s. Whoever stays gets told that something takes the warmth, then which thing the cold comes from | Move it next to the stove |
| Wall | Wet prints that end at a wall | Hold E there, then fight |

- From the third ride on, faces can come to the windows. Hit them before the fourth knock.
- In a tunnel something with your face can stand in the train. It moves only while you look away.
- From the third stop on, a stop can have a queue. They wait until somebody comes too close.

## The station

After three stops, the Nuclear facility stays on the page of routes until the crew visits it. The page asks once more before it takes the crew there, because there is no way back: neither the route table nor the lever answers at the plant, and only the fall of the Custodian wins the round. Hold G to see the next objective, the optional coolant loops and the state of all eight pressure doors.

1. Find the gate wheel in the hut by the rails. Follow the trodden snow to the south gate and hold E to fit the wheel.
2. Walk or dash toward an unlocked, unused pressure door to open all three panels. E can also open a door. Check that the wing panels respond and that a crew member standing on the threshold prevents closure. A door deliberately shut against a pursuit stays shut until reopened or broken. Visitors must walk around the outside of the plant while the gate is sealed.
3. Put four pieces of coal from the bag into the turbine. Each piece closes one of the four contacts above the rotor. The plant lights come on in sequence. They lead to the fuel cradle through the hall or the service gallery.
4. Either pump can be primed after power returns. Check the green tanks in the laboratory and the blue intake fan in the gallery. The first opens a shortcut to the platform. Each cuts the unshielded dose rate by 35%, keeps the Custodian open for 0.8 seconds longer, lets its rods burn out sooner and shuts one of the six jets of the vessel. Both leave the beam one arm. A tank in the hall glows blue for each.
5. The sleepers react within 1.6 tiles. Hold E for 2.4 seconds at the cradle. Power fails, the lights change colour and the Custodian wakes. The first sleeper rises after 3 seconds, then another every 2.5 seconds. Crawlers climb out of a pool that somebody can see after 14 seconds, then every 16, and drop rounds.
6. Extracting the core switches "Nothing hurts me" off, so key 4 leads into a real fight. The hall stays warm for it. The Custodian breaks at 66% and at 32% of its health. Check that it never stands for more than 1.5 seconds unless its vents are open and blue. That takes a ram into a tank or a wall, or a landing on a rod in the floor, and lasts 2.2 seconds without a pump. In the second phase the crane carries it over the hall. In the third the vessel blows steam and turns its beam by turns. Cover blocks shots, steam and the beam, but nothing that falls. Destroying the Custodian wins the round and unlocks the Organ gun.
7. The case takes both hands and reduces speed to 60%. You can walk through the train door with it. Dashing and using a field tool are blocked. Striking or shooting puts it down. Reclaim it with E. A closed plain door holds for 6 seconds against one pursuer, a steel one for 14 seconds.

The core adds up to 8 units of dose per second in the hall, capped at 70. Carrying the case adds 0.3 per second. Dose recovers at 0.14 per second away from the source. The lab locker holds a counter.

## Hand-drawn branch lines

Once the crew has seen two regular stops of a land, the route page adds a sketched way to its boss, the
last row of the page. It is optional and never replaces the regular ways or the Nuclear facility. There
is one boss at a time and no limit in a round. One that has fallen does not come back, and one that was
passed up or fled from is offered again as long as the train is in its land. Works and Woods have two.
Behind a boss the way always leads to other lands.

Each boss that has fallen takes 10 % of the health of the guardian in the Nuclear facility, at most half.
The row of the facility says so. "One more boss is beaten"
under "City, ice and institute" on the debug page counts one without a fight.

| Branch | Rule to test | Boss counterplay | Reward |
| --- | --- | --- | --- |
| Foundry line | Keep shots, blows and dashes quiet | The Smelter: stand in front of a wall, a wreck or a tank when it charges, and hit it while it is cracked or vents. A stoker that bursts beside it cracks it as well | 3 shared scrap and 2 personal embers each |
| Sawmill line | Move between tree cover and open glades | The Sawyer circles, rushes, and throws a blade that it catches somewhere else, so both lanes count. Stand in front of a tree when it rushes: it fells the tree and is stuck for 2 s. It also cuts trees so that they fall on people. Run around the tree in time and it falls on the Sawyer. Below 40 % it rushes three times in a row and stalkers come | 3 shared scrap and 2 personal embers each |
| Observatory line | Watch the gust warning and wait in a hut | The Stargazer: keep moving under its stars, stand between its rays, stay close so that a star comes down on itself, and hit it in the gust | 3 shared scrap and 2 personal embers each |
| Breakwater line | Carry lightly and step ashore to rest the ice | The Icebound jumps at people, and a circle and then a ring around it come down, so step back in after the circle. Each landing cracks the ice, and where it lands twice, it falls in and is open for 1.8 s. It hurls its anchor along a lane and hauls itself after it, or swings it around itself, and right beside it is safe then. Below 50 % it sheds its ice, slides up to three times in a row and hurls three anchors, and two walkers climb out of the water | 3 shared scrap and 2 personal embers each |
| Flooded station | Throw the pump switch and watch the lower concourse change | The Drowned swims to people under water, where one sees its wake, and comes up in marked circles, two or three in a row. It also sends a swell along a lane, lets six spouts rise around somebody and then one in the middle, and draws whoever is near towards its fists. Below 50 % it is faster, a ring follows the last circle, a second swell comes to one side of the first, and two walkers come up. With the pumps on it lies stranded, then crawls to the switch and tears out the cables. Whoever stays close makes it stop to slam | 3 shared scrap, 2 personal embers each, then choose one of two shared blueprints |
| Crevasse line | Leave the marked ground, on foot or with a dash | Lead the maw into a rock while it ploughs after you, or let it bite a burning flare, and it lies open longer | 3 shared scrap and 2 personal embers each |

Step off the train to shoot a branch boss. Shots fired aboard cannot hurt it, even through an open door.
A hit from beyond its sight can draw a counterattack.

No boss has armour. Every blow is marked on the ground at least 0.6 s ahead, and some of its big moves
leave a boss open. The maw cannot be hit under the ice, and takes everything above it. The Smelter and the
Stargazer take half as much again while they stand open.

- The Smelter has 640 health, the Icebound 600, the Sawyer 580 and the Drowned 540. Alone with the first gun each takes about a minute without a miss. They choose their next move by lot, never the same twice in a row, and walk while they get ready for it. What they call comes twice, at the change and near the end, two at a time and three for three or four people.
- The Smelter pours a lane of slag that burns for 6 s, spits slag at people while it walks, slams a circle and then a ring around it, and charges. A charge into something solid cracks it for 1.5 s. Below half its health it is faster, pours three lanes one after the other, charges twice, leaves fire in its steps, calls stokers, and vents for 1.2 s after some moves.
- The Stargazer, the Tenant, the Maw and Specimen Nine draw their next move by lot, never the same twice in a row, and most of them they do on the move.
- The Stargazer has 640 health. It floats while it calls stars, every second one where somebody is going, aims rays, or turns five of them like the hand of a clock. Whoever comes within 2.7 tiles is thrown back, and it darts away. A star that comes down on itself opens it for 2 s. It rests for 1.6 s after every fourth move. The gust throws it off for 2 s, its guard is down until the wind falls, and its stars go astray. Below half its health lights go round it, it calls four waves of nine circles with one gap that moves, and two drifters come with each gust, three for a crew of three or more.
- The Tenant has 640 health. It walks while its searchlight looks for somebody, leaps onto people, over walls too, and shoves whoever hugs it. Losing somebody out of its light blinds it for 2.3 s. Below 60 % glass falls and stays. Below 30 % the lamps go out, it runs hidden and lunges at noise, and two or three listeners come. If a lunge crosses a heap of glass it slips and lies open for 2.2 s, and the heap is gone.
- The Maw has 480 health. It bursts out, breaks lanes, ploughs after somebody for up to 4 s, and leaps from hole to hole. A rock or a flare stops it for 3.3 s, otherwise it lies there for 0.8 s. Below 60 % and 30 % lights go round it, under the ice too, it does more in a row, and burrowers come.
- Specimen Nine has 700 health. It lunges, strikes around itself, and spits three or four times. Each puddle stays for 6 s, takes warmth and slows it too. It spits out of a tank while it heals. Leaning on a tank does not hide anybody. Below 60 % two small copies do everything after it, and below 30 % it leaves the tanks alone and is out of breath after every fourth move.
- A stoker of the Works bursts 1 s after it falls, 2.2 tiles wide, and burns the others too. A drifter of the Waste can hardly be seen until it aims for 0.85 s, fires once and leaves with the wind.

What a boss wants is said once the train stands. At the Observatory a gust blows for 6 s out of
every 20, the first one 4 s after arrival. In the open it costs as much warmth as a storm.

The row can be declined. Test that the branch map has a reachable boss arena, a reachable
locker, and an outward route back to the train. Retreating keeps the ordinary route available.

At the flooded station the pump switch changes the water level. A powered pump opens the lower
concourse, then the tide returns after a short interval. Break the prize locker to bring the two
facility drawings home. Once everybody is aboard, choose one drawing. The choice is shared by the
crew and the other drawing is gone for this round.

Every hand-drawn facility has one marked cache that offers two recipes the crew does not already
know. Foundry offers longarm, hot, spike or barrel. Sawmill offers drum, spike, scattergun or hot.
Observatory offers organ, barrel, longarm, drum, hot or spike. Breakwater offers scattergun, hot, spike or drum.
The Flooded station offers longarm, hot, spike or barrel. The pair is shared, and the unused drawing
is lost when the crew chooses one.

Each boss leaves something for everybody who has hit it, and 12 rounds with it. No bench makes the four
guns, and "All weapons" on the page for trying things out gives them as well.

| Boss | Leaves | What it does |
| --- | --- | --- |
| Foundry | Slag thrower | Harm 5, reach 7, holds 5. The snow burns for 4 s where it lands, 1.2 tiles around, but not aboard |
| Sawmill | Saw launcher | Harm 9, reach 22, holds 3. The blade comes back from four walls and can hit the same ones again |
| Breakwater | Ice lance | Harm 10, reach 15, holds 4. Goes through five, who walk half as fast for 4 s, a boss a quarter slower |
| Skyline | Arc gun | Harm 7, reach 8, holds 6. Jumps up to 4.5 tiles to the next one, three times, with a fifth less harm each |
| Observatory, Flooded, Crevasse, Vault | Long barrel, drum, bayonet, hot rounds | As from a bench |

"Trophies" on the title shows what has been earned in all rounds, and lets one wear a cape for each boss and something on the head for six of the achievements (three beaten, a quiet stop, bare hands, an aurora, the chain of the arc gun, all beaten), one of each at a time. The page shows it on oneself, also before it is earned, and the others see it.
Open **Stamp book** there. On a regular run, open a district case and check that all players keep a stamp for that stop after restarting. Returning to the same stop should keep a single copy. Jumping there in the solo tour should leave the book unchanged.
The file is `Snowfear/trophies.txt` beside `sound.txt`.

## From the middle of a round on

Not more than one at a time of each kind, and some stops of rest between two of the same. Each has a row under "Make something happen".

| Kind | What you notice | What it costs | How to end it |
| --- | --- | --- | --- |
| Tunnel, from the fifth stop on | It does not end. The same lamp comes by again and again, with somebody who holds it, each time a step nearer to the side door. The stop comes no closer | The fire burns on. At the fifth time it is aboard, and it moves only while you look away | Go slowly. On the low notch it falls behind, two steps each time, and a train that stands leaves it there too. Driving faster brings it sooner |
| Rider, from the fourth stop on | It comes in on the back of somebody who was outside for a while. They do not get warm beside a good fire and hear a second breath. A friend sees it all the time and reads how to get it off, who carries it never does. Alone one sees it for a moment now and then | 1.3 warmth a second, aboard too, down to 15 of 100 | A friend strikes it off. Or turn your back to the stove, or to a flare, for 2.4 s. It falls down as a crawler |
| Fire in the snow, from the second hard stop after the first on | It burns in the open, and somebody you know warms their hands at it. With two each of you sees the other one there. The needle climbs, but the flame stands still, with a bright blue heart, throws no sparks, and the ice at the edge of the picture grows | 1.4 warmth a second on top of the cold, and nobody sees it on the gauge until they walk away. It stops at 24 of 100 | Strike it, or throw a flare beside it. The flame breaks and leaves coal, and the one beside it gets up |

## For testing

The debug build (`mise run play-debug`, `mise run web-debug`) has a page for trying things out behind T and the pause: `src/tryout.rs`. On its title page, 2 starts after four stops with the first gun and the Infirmary won, and with enough in the stores for the radiator of the Armoury. 3 starts with the Armoury won too, scattergun, tin and coat, on a ride on which the other train is already near.

In the solo debug build, start at the title with 4 for the plant. Once stopped, four more presses take you through the gate, to the running turbine, into the hall and to the cradle. To operate the machinery, use I to visit the wheel, gate and turbine or J to visit the two pumps. Press or hold E when prompted. Use 5 for Works, 6 for Woods, 7 for Waste, 8 for City, 9 for Ice or 0 for Institute. Repeat a number to cycle its districts. I jumps to the first street. J visits the two shelters. L rides the train into the same stop so you can watch the country pass by. B visits all eight branch fights, starting in the current land. Move or attack to start one. N changes the light, O hides the instruments and K equips all field tools and recharges them. These runs do not write progress.

Desktop saves live in `legacy.txt` beside the sound settings. The browser uses local storage. Version 2 adds marks and learned and equipped ranks after the number of rounds given up. Marks and hearts to spend, the cold and the weapons follow after those. Old saves start with an empty skill book. On desktop, `SNOWFEAR_LEGACY="1 3 1 4 1 6"` runs with a temporary record (version, rounds, wins, face, gun, best level).

## What to watch for

- Do they start another round without being asked?
- Do they go back in to warm up and out again, or leave after one trip?
- Do they open the fire to full on purpose, and do they turn it down in time?
- Do they throw a flare at a later stop without being told?
- Do they run into a cold car on their own, and do they come back in time?
- Do they switch a car off before a long stop, and do they miss what it gave?
- What do they lay out first, and do they find out alone how to put up what they have found?
- Do they ever fire a shot when they wanted to work, or the other way round?
- Do they shut the window, or do they shovel against it?
- Do they run from the other train, or wait for it?
- Do they still shoot or throw anything in by accident?
- Do they leave when they hear the calls, or only when hands are at the windows?
- Do they understand that the fire holds the visitors off?
- Do they find the lever when they need it, and is its price felt?
- Do they rest on rides, and is anything missing then?
- Without coal, do they break something up or give up?
