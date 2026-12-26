# Up to four on the train

Plan of 2026-12-25, reviewed once by Fable. Part 1 is built. Thomas asked for it after two could play: "plan it for up to 4 players".

## What it is like
- One code for the whole evening. The host makes it, and up to three friends join with it, one after the other. The title says who is here.
- Whoever joins while a round is running waits, and is in it when everybody is back on the title page.
- Whoever leaves or loses the connection is gone, and the others play on. What was in their bag lies in the stores, and the core lies where they stood. When the host leaves it is over for all.
- Four different people on the train, and the words name them: "The welder is down." Nobody types a name.
- Everything else stays as it is for two (`docs/coop.md`): the train, stores, levels and recipes belong to all, and each has their own warmth, bag and pages.

## What stays, and why
The lockstep stays: every computer runs the whole game, and only keys go over the line. Each stream of keys is about 1 kB a second. The host sends nine of them with four players, roughly 60 to 80 kB a second with everything around them, which any line can do. The lockstep does not care how many creatures there are, and the test that finds differences exists. A server of our own or one computer that decides everything would mean rewriting every rule.

Most rules know only one player and run once for each (`src/turns.rs`). They need no change for four. What does need one is below, and it is the whole list.

## 1. Seats instead of "me and the other one" (first, alone, no new behaviour)
Built. What the other parts build on:

- `Run`: `taken()` (numbers of the taken seats, the one place that counts them), `players()`, `person(who)`, `people()`, `others()`, `skins()`, `skin()`, `driver`, `seat(skins)` for a new round, `leave(who)` for whoever is gone.
- `turns::Others`: `of(&run)` for the pages and keys of everybody but whoever is on turn, `all()` for every seat.
- `Party`: `seats()` says who sits down for the next round, `next()` gives the `Deeds` of every seat. For part 2 these two are the seam.
- `Own::others`: where the others are, by seat. `hud/friend.rs` has one label for all of them, for whoever lies there first.

`run.leave(who)` only empties the seat. Their figure, bag and the core are left for part 2, and so are the questions under "After somebody has left".

Everything about one player gets a seat from 0 to 3. A seat keeps its number for the whole round, also when others leave, so an empty one is `None` and nothing moves up.

| Where | Today | Then |
| --- | --- | --- |
| `Run::me`, `Run::mate`, `Run::turn` | the other one in an `Option<Mate>` | `seats: [Option<Seat>; 4]`; `turn_to(who)` swaps `me` with a seat, as it does now |
| `Run::players()` | 1 or 2 | how many seats are taken; `for_each` goes over those |
| `turns::Other` | one set of controls, page, aim, feeding | one for each seat |
| `turns::each`, `take_turns` | `0..2`, one is `Away` | the taken seats, all others are `Away` |
| `steps::take_step`, `Party::next` | `[Deeds; 2]` | `[Deeds; 4]`, empty seats do nothing |
| `Run::skins: [Skin; 2]` (`run.rs:319`, swapped in `turn_to`) | mine and the driver's | the skin lies in the seat, the driver's in `Rival` or a field of its own |
| `begin_anew`, `deal_anew`, `start_run`, `go_on_alone` in `main.rs` | one mate | a list of seats; `Wardrobe::deal` gives five different people of the nine, four and the driver behind |
| `Local<[_; 2]>` in `loot.rs` (streaks, was_full) and `spots.rs` (has_warned) | two | `[_; SEATS]` |
| `menu.rs:503`, `journey.rs:566`, `intro.rs:133`, `rival.rs:334`, `back_to_title` (`main.rs:628`), `start_run` | ask `Other` for one page | ask all taken seats |

Rules that pick "the other one" and have to choose among several:

| Rule | Whom it takes |
| --- | --- |
| `mate::pull_up` | the one who lies under the pointer (the target knows the entity) |
| `rider::strike_off` | the nearest within the swing; at the same distance the lower seat |
| `Run::fall` | it is over when nobody stands any more |
| `Run::waits_for_mate` | anybody outside |
| `lying_fire::look_familiar` | the next taken seat after one's own, only a picture |
| `Run::person`, `Run::is_anybody_ridden` (`rider.rs:64`) | the seat, all taken seats |
| `stops.rs:1253` (more creatures if there is a mate) | by the number of players |
| `Own::mate`, `hud/friend.rs`, `art.rs:806` | all others |

Words that say "your friend" are in `journey.rs:361`, `interact.rs:216`, `273` and `276`, `rider.rs:282`, and `party.rs:80`, `290` and `343`. They change in part 3.

Done when: two players work exactly as before, and all tests pass without a change to what they check.

## 2. The connection: a star with the host in the middle
Built. What the interface can ask `Party`: `seats()`, `me`, `news()`, `waits_for()` (the seat everybody waits for), `last_gone()` (who, and why), `at_the_door()` (only the host knows). The host can put somebody out only while everybody waits for them (`can_go_on_without()`).

tailcat's server already takes several streams on one address, so the code stays one code.

- **Guests only talk to the host, and the host passes keys on.** The notes on each line arrive in the order in which they were sent, and that order is what makes leaving safe (below).
- **`Note::Keys` gets a seat** and every note a session number (one byte).
- **Where it lives.** Passing on, sessions, joining and leaving belong into `Party`, not into the thread of the tunnel. The test with random keys joins the computers there, so only what is in `Party` is tested by it. The tunnel gets a list of lines instead of one: `Link` and `News` say which guest they mean, the listener stays open after the first guest (`tunnel.rs:92` drops it today), and `meet` greets several at a time (today a newer visitor takes the place of the one before).
- **Joining starts a new session, and it does so in a step.** It only happens on the title page, but that page runs in lockstep too, and a guest can be some steps ahead or behind. So the host does not send `Start` to be obeyed at once. It puts it into its own keys, and everybody obeys it between two steps, in the first step in which the title page is there, before a round can begin. In the same step the host sends the newcomer theirs. `Start { session, seed, delay, seats, you }` makes everybody begin the world anew, as two do today.
- **Notes have a session number** (one byte, compared for equality). A guest's keys for the old title page that are still on their way are thrown away by it.
- **What the group has earned goes along.** Today a start takes the memory of earlier rounds away (`begin_anew`). The host sends its `Legacy`, six small fields, with every `Start`, so that somebody who joins does not wipe the evening. Each computer still keeps its own for the time after it.
- **While a round runs** the host lets newcomers in at the door, compares the build, measures the way and tells them `Wait`. A fifth one hears `Full`.
- **Delay.** From guest to guest it is two ways: half of one round trip and half of the other. The delay for all is the sum of the two slowest, where the way of the host itself is zero, plus 2 steps for two players as today and 3 for more, because keys that are passed on wait for the next frame of the host. It stays between 3 and 15. Two good lines in Germany give 4 to 6 steps, at most a tenth of a second.
- **Leaving.** The host puts `Left { seat }` behind the last keys that it has passed on from them. A queue of keys can therefore end with "left", and everybody takes that seat out of the world in the step in which that entry comes up. It is the same step everywhere, because everybody counts the same keys. The host does the same when everybody has waited 30 s for one seat (it was 10 s until a short gap in the host's wifi threw out everybody), and earlier if the host presses ESC after 3 s. It only counts for the seat whose empty queue the step waits for: when one line is dead nobody takes a step, so all of them are silent.
- **After somebody has left** the rules ask once more what they otherwise ask only when something happens: whether anybody still stands (`Run::fall` asks only at a fall, and those who lie cannot do anything), whether the world still has to stand still for a page, whether all rest, and whether all are aboard. Without that a round with only fallen people would never end.
- **Comparing.** Each guest sends the sum of its world to the host. Who differs is put out like somebody who has left, and the others play on. They are told why, not "Your friend has left".
- **Pace.** A guest compares itself with the host, the host with the slowest guest. The plate "Waiting for ..." names whom everybody waits for.
- **No move of the host.** If the host is gone, the round is over. Handing it over would need a second connection between all guests.

Done when: the test with random keys (`two_computers_stay_in_the_same_world`) runs with two, three and four computers with different frame rates and slow lines, somebody leaves in the middle of a round, also as the last one who stands, somebody waits at the door and gets in right after "again", and `cargo test the_internet -- --ignored` meets with three.

## 3. Seeing four people
Built. For part 2: fill `waits_for` in `src/hud/friend.rs`, and say `run.name(who)` of whoever leaves before their seat is empty. The places on the title page follow `run.skins()` by themselves.

- An arrow for each friend outside the picture, in the colour of their seat, and red for whoever lies there. Two arrows on the same spot move apart.
- The words take the name of the person: "the welder". Nine short names, in `wardrobe.rs`.
- Title page: the four places with the picture of whoever is there, "3 of 4 are here", and the host can begin at any time.
- "Two of four rest" at the route table, and who is missing when the train wants to leave.
- `MAX_FIGURES` (12 shadows) and `MAX_LAMPS` (24) stay. The nearest count, which is only the picture.

## 4. Balance
Measured on 2026-12-26 with bots that play by themselves, 12 rounds of up to eight stops for each number of players. `cargo test how_the_bands -- --ignored --nocapture` prints it again, `BANDS=34` and `ROUNDS=24` choose what. ± is how far the mean itself may be off.

| | 1 | 2 | 3 before | 3 now | 4 before | 4 now |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Stops, at most 8 | 6.7 ±0.6 | 7.7 ±0.3 | 8 | 8 | 8 | 8 |
| Falls of each | 0 | 0.25 ±0.10 | 0.22 ±0.09 | 0.14 ±0.10 | 0.17 ±0.06 | 0.15 ±0.05 |
| Warmth that creatures took from each | 333 ±46 | 203 ±27 | 121 ±9 | 118 ±15 | 134 ±18 | 101 ±13 |
| Kills of each | 48 ±7 | 39 ±3 | 35 ±1 | 34 ±2 | 32 ±1 | 32 ±1 |
| Coal in the stores on leaving | 11 ±0.5 | 32 ±2 | 45 ±2 | 37 ±1 | 58 ±2 | 39 ±2 |
| Wood and scrap on leaving | 33 ±4 | 93 ±5 | 132 ±3 | 108 ±2 | 166 ±4 | 113 ±3 |
| Seconds at a stop | 82 ±5 | 87 ±2 | 82 ±1 | 82 ±2 | 80 ±2 | 75 ±2 |

What grows with the number of players:

| | 1 | 2 | 3 | 4 |
| --- | ---: | ---: | ---: | ---: |
| Creatures in waves (`for_two`) | 1 | 1.5 | 2 | 2.5 |
| More of them at a stop | 0 | 2 + trips | twice that | three times that |
| What a stop has to give | 1 | 1 | 1 | 1 |
| Bodies with something on them, embers aside (`bodies::spill`) | all | all | 2 of 3 | 2 of 4 |
| Costs, coal for the fire, time until visitors | 1 | 1 | 1 | 1 |

- The quarter more in the heaps for the third and the fourth is gone. Most of what they had too much of came from bodies: twice the people kill nearly twice as many.
- **Three and four are still hurt less than two.** More creatures at the hard stops did not change that. With 3 or 6 more for each hard stop and each person after the second, only the kills went up. More of them from the first stop on killed one band of three at the third stop, which is meant to be gentle.
- The bots always get away from the other train and mostly leave before visitors climb in. So the rounds say nothing about `for_two`.
- No limit for how many come at once until the bots or a play test show that it is needed. It would be a new rule in a place where computers easily differ.
- Resting needs everybody and the train waits for everybody, as today. Whoever blocks the others by not being there can be put out by the host on the pause page.

## Order and size
1. Seats (part 1), alone. Everything else builds on it, and it touches files everywhere.
2. The connection (part 2) and the picture (part 3), side by side.
3. Balance (part 4), then four windows on one machine, then an evening with real lines.

Measured by round 3, which took 2 and a quarter hours with its builds, this is 3 to 4 hours of agent work, most of it builds and tests. Parts 1 and 2 touch what can only go wrong together (concurrency), so they get their own review.

Risks, the largest first:
- **One slow line slows everybody.** That is the price of the lockstep. The plate that names them and the host's "put out" are the answer.
- **A difference between computers is four times as likely to be met.** The test with four computers has to run before any play test.
- **The car is small.** Four people and a fight in 4 by 9 tiles may be too much. Only playing will tell. Friends do not block each other's way today, and that stays.

## For Thomas to decide
1. Somebody leaves in the middle of a round: the others play on (planned), or the round ends for all as today.
2. Four are more than twice as strong. More creatures and a bit more loot (planned), or also costs that grow.
