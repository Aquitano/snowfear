# Round 4: after the first evening with friends (2026-12-25, 21:00)

What Thomas said after playing with friends, in his words:

1. "first of all, we should have exactly that it works with multiple people" → up to four, `four-players.md`.
2. "you level up only if all the people are running. So maybe that once you start running, that you get the upgrade screen that it doesn't impact the actual flow between the rounds." → the cards come while the train drives with everybody aboard, never at a stop.
3. "the corpses are way too much. Maybe they need to disappear or be a bit more opaque or smaller. They clutter too much."
4. "somehow they destroyed something in the second carriage … The medical bay. We couldn't repair it, so it was always cold after we unlocked it. So this needs to be unlocked."
5. "for the skills, if multiple people are there, can each one take their own one or how does it work? I feel like oftentimes I see the same skill twice … either we need to confirm that all of them pick the same thing or the majority, or each one can choose their own one. I feel like that would be better." → each chooses their own.


Later the same evening:

6. "I feel like we share the same ammunition. It makes sense, but I feel like you need to introduce that a bit more."
7. "maybe have better visuals when you are dead and when you nolonger"
8. "I feel like we need polishing, but try to, as quickly as possible, give me the next release."

## Where it stands
- v0.1.2 (c2872dd, released 21:15): 2 to 6. The cold second car was most likely its switch: one press beside the stove turned it off, a cold car is where they climb in, and what broke there could not be mended ("Too cold to build"). Now a car is turned off by holding, and what is broken can be mended in the cold.
- After it: 7 (`src/brink.rs`, `src/hud/down.rs`), the small bugs from the review of v0.1.2, four seats (part 1 of `four-players.md`).
- Being built: the connection for four (part 2), seeing four people and balance (parts 3 and 4).
