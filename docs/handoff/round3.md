# Round 3: more to explore (2026-12-25, for tonight)

SPOILERS. Thomas wants to be surprised, so nothing of this goes into what he reads.

He said after playing round 2: "It's really good now." And then: "In 3 hours, I want to play with my friends … something that is finished, polished, and has many different maps, different things you can explore. Maybe later on also more unique anomalies and more unique things to explore. Like maybe later on you find an abandoned nuclear research facility you can get into. Get a custom item so that you actually get rewards." Earlier: later "long places (mine, laboratory) with warm spots, shutting and listening at doors", "harder-hitting horror anomalies", rewards that change what one can do outside instead of raising a number, few materials, few words.

**Everything has to be committed by 18:45.** At that time it is merged, reviewed and played. Work so that each commit could be merged as it is, the most valuable thing first, and leave out what does not get done. A few places that are finished are worth more than many that are half done.

## What holds for all three
- It fits the world: frozen, brutal, quiet, few words, hard pixels, the palette of `src/art/palette.rs`. Draw with the tools that are there (`src/art/*`, `src/things.rs`) and look at your pictures next to the old ones. No new material, no new currency.
- Everything new works for one and for two players: read `docs/coop.md`. No result may depend on the order of a query (`by_place`), on the player at this computer, on wall clock or on `f32::sin`. Random numbers only from `Run::rng` or `Chance`.
- No page of explanations. One line when something is found, a prompt when it can be used.
- Shots and blows stop at walls, creatures find their way, nobody gets stuck. A bot goes through all stops in the tests (`Stop::ALL`), so new ones are played by them too.
- A new thing can be reached from the debug page (`src/tryout.rs`): stops through the page of stops, the rest with a row or by calling it again.
- `docs/playtest.md` gets what is new, short.

## MAPS (owner of `src/stops.rs`, `src/art/halts.rs`)
Four new stops beside the five, each with one idea of its own that one can play with, one landmark that is seen from the train, riches of its own, and one corner that only somebody finds who looks for it (with a found thing for the train or something better). Not five variants of a hut. Suggestions, take better ones if you have them:
- A signal box: dark all around, inside a switch that wakes the floodlights for a while. They do not come into that light.
- A frozen lake with a ship in the ice: the ice carries somebody with a light bag. It cracks under a heavy one, with a warning first.
- A dead passenger train on the next track: one walks through its cars from end to end.
- A village with a bell: whoever rings it draws everything there to the bell, away from the rest.
The route page has to stay readable, and the first three stops of a round stay gentle.

## STATION (new file `src/station.rs`, smallest hooks elsewhere)
An abandoned nuclear research station, the big find of a round. It appears once in a round as a third way on the route page from the fourth stop on, with a mark of its own.
- A larger place with a real inside: corridors, several rooms, doors that one opens and shuts, dark until something is done about it.
- It turns the rule of the game around: inside it is warm, the deeper the warmer, and that is what is wrong with it. Whoever stays in the warmth of the core takes a harm that the fire at home does not heal at once. One hears it before one sees it (ticks that come faster).
- A small chain to get in and to the bottom, solvable without a text: find the thing that opens the door, bring power back with coal from the bag, get down to the core, get out again while the place wakes up.
- The reward is a thing that exists only here and changes how one plays from then on. Suggestion: the Core in its lead case. It is carried in both hands and slowly, is put up in the train like furniture, and heats the car where it stands without any coal for the rest of the round. Its price: they come sooner to a train that carries it. Maybe a second, smaller find for whoever searches the rooms.

## ANOMALIES (`src/haunt.rs`, `src/dread.rs`)
Three new ones that hit harder and are unlike the four that are there and unlike each other, from the middle of a round on. Each leaves a trace that can be noticed, costs something that is felt, and can be ended by somebody who understands it. At least one of them happens outside at a stop or with the train as a whole, not with a thing in a car. With two players at least one should use that there are two (one sees something that the other does not, or somebody is there twice). No jump scare that is only loud, and nothing that ends a round without a chance.

## Working fast on a full machine
- First `cp -a /home/dev/.t3/projects/snowfear/target ./target` in your checkout: it saves the first quarter of an hour of building.
- Everything that builds goes through `q` (`q bash -c '...'`), which has two slots for all of us, exit 75 means retry. Never hold a slot for something that does not build or test, look at pictures outside of it, run only the tests you need (`cargo test name`), and the whole suite once at the end.
- One browser at a time, and quit it when you do not look at it.
