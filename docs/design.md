# Design notes after the second pass

The loop has changed since these were written. You now start with an empty car, build and place things yourself, and lose everything when all players die. What the game does today is in [playtest.md](playtest.md). Where the two disagree, that one is right. The kit page, the key and the prices below are gone.

These notes give away the whole prototype. Three designers looked at it independently, one at the rules and numbers, one at suspicion, one by playing. This is what they agree on, where they differ, and what I decided. Nothing below the section "Later" was built then. One passenger is in the game by now, and so is playing with two, which has [its own notes](coop.md).

## Why a wrong chair works

You are the only record of your own room. The tunnel is the right moment, because people miss large changes across a short gap unless they were watching that thing. So the fear is "I should know this, and I am not sure I do". It needs two halves. The room has to be familiar, which takes two quiet trips in which nothing is wrong. And the evidence has to have an ordinary reason too, which is why your own things sometimes slide.

It wears off when the game remembers for the player. Today E still does that. Every copy has one fixed wrong sentence, so pressing E on everything finds it for free.

## The choices in one real run

1. **The kit.** Five flares, or two fire cans and one flare, or one can and three flares. More safety from strangers, or more time outside.
2. **The first stop.** Halt 14 costs 1 coal and gives coal back. The Weather post costs 2 and has the pry bar. The route table shows when you arrive and whether it will be light.
3. **The fourth sack.** With three things in the bag you are a little faster than a stranger, with four a little slower. This is the best number in the game.
4. **Fire or flare.** A fire can keeps you warm for 36 seconds and draws idle strangers. A flare drives them off for 8.
5. **Sleep.** It brings back lost warmth and cures frostbite. It also means you did not see the tunnel.
6. **After the tunnel.** Look, ask, or burn it. Burning the wrong thing costs 12 warmth for the rest of the run.

## Where the three agree

- The way home with a heavy bag is the best part, and the second car opening is the best reward.
- The proof is free, and mistakes cost little. Coal that was stolen comes back in full.
- Stops do not change between visits, so a second visit is an errand.
- A wrong person should be judged by what they do, not by an examine key.

## Where they disagree

| Question | Rules | Suspicion | Playing | Decision |
| --- | --- | --- | --- | --- |
| Should a copy stay still at rail joints? | Yes, it rewards listening | No, it gives the answer every second | Yes, by sound | No. The whole car lurches a few times per ride, and the copy follows a fifth of a second late |
| Frostbite cured by sleep | Only if sleep costs something | Good, a sleeper has no evidence | Cut it | Keep it and watch whether anyone hesitates before sleeping |
| Kit page in the first run | Fine | No view | Hide it at first | Keep it. Thomas asked for it. Measure the seconds spent on it |
| Price of burning your own thing | Keep 12 | Lower it to 8 | Too cheap overall | Keep 12 until the other side of the scale costs something |

## What I would change next, in this order

1. **Details you set yourself.** Using a thing changes its sentence. You refold the ticket under the chair, and the note says so. A copy still has the old ticket. For a thing you never touched, both sentences read the same and E proves nothing. This keeps the look key honest and makes the room yours.
2. **Every stop gets one job.** The plough also needs a coupling from the far corner of the Cold store, which fills two slots. Emptied heaps stay empty. A player who knows everything now needs two trips, about four minutes. This makes it three or four.
3. **Move the pry bar.** It lies in a random locker at one of the three stops, and the line on the route table hints at it. The first choice of each run is then a real one.

How much a missed copy should cost is open. Thomas is deciding that separately.

## Later: threats with their own story

Each threat belongs to one stretch of the journey and has a beginning, a middle and an end. The player learns it by its habits.

| | The thief (in the game) | The heavy one | The passenger |
| --- | --- | --- | --- |
| How you find out | Something is one too many | At the stop, before you choose to travel: blood under the bunk, a bent bolt | They ask to come along |
| During the ride | Takes coal, changes its disguise, then stands up | Waits until the tunnel, then breaks what keeps you alive | Lives in your room and has habits |
| What it can cost | Coal | The stove pipe, the heating, the bench. All of them can be repaired with scrap | Trust, a bunk, coal |
| How to avoid the worst | Look closely | Do not leave yet. Search the car while it stands, or bolt it in and ride without that car | Watch, then decide at the next stop |

Rules that hold for all of them:

- Strong threats give unmistakable evidence before the journey starts. Leaving anyway is the player's choice.
- Normal swings never damage furniture. Destroying your own things stays a separate long press.
- Ordinary objects are never secret helpers. Something inhuman that helps is a passenger, and it helps in a way you can see and expect again.
- A scanner may come later. It says which half of which car, once per ride, for one coal. It never points at a thing.
- Never name the thing, explain why it copies, or show a meter.

## Later: passengers

A wrong person is not badly made. They are late. They know you up to a certain evening. Three sketches:

- **Oskar** counts his shovels aloud. The wrong Oskar continues yesterday's count.
- **Vera** is half deaf and always answers late, which is innocent. She burned her right hand here and uses the left. The wrong Vera pours with the right.
- **The tall man** is not human and does no harm. He never sleeps, never eats, and stands with his back to the stove. On his watch the coal is always right. Players can learn that and choose to keep him.

Being wrong hurts both ways. If you put off a real person, nobody watches while you sleep. If you keep a wrong one, every report from their watch is worthless.

**Smallest test, before any system.** A first version of this is in the game now, with one woman who waits at the second stop. `playtest.md` says how it works. The original sketch: After the second trip one person sits in the workshop. A coin decides what they are. E gives their own words and no verdict. Their breath shows at the open door, or it does not. One belonging has moved while you slept, or not. At the next two stops you let them stay or put them off. It works if two of three players go back to check something and can name what they saw.

What the code should respect until then: one thing aboard at a time, a disguise that can point at a person as well as a belonging, and boarding, tunnel and sleep as the only moments when it acts.

## Later: a finite campaign

The goal is a campaign with an ending, played with friends, at least ten hours in the first full version. No endless mode.

**A region** is one hub, four or five stops around it, one large repair, one threat and one passenger. The hub is where the train is turned round, repaired and slept in. It differs from the others by what it lacks: a yard without coal, a harbour without light, a town that is still lit and empty.

**From one hub to the next** the train crosses a gap, as it already does at the end of this prototype.

- Each gap needs one named part, built from what the region holds, and a full tender.
- The crossing is one long ride of 6 to 8 minutes with two tunnels, and nobody can get off. Whatever is aboard comes along.
- The line closes behind you. You keep the train, its cars, your people and your belongings. You leave the map and what you stored outside.
- The game saves on arrival. Losing the train sends you back to that hub.

**Playtime budget. This is a hypothesis, not a measurement.** The only number we have is the prototype, meant to take 10 to 15 minutes.

| Part | Guess |
| --- | --- |
| First region, learning included | 1.5 h |
| Three further regions, five or six journeys of about 20 minutes each | 3 x 2 h |
| Four crossings with preparation | 4 x 20 min |
| Last region and ending | 1 h |
| Lost trips, detours, talking | 1 h |
| Total | about 11 h |

The weak number is the 20 minutes per journey. It must come from choices and not from longer walks. Build one region completely and time it with three groups before planning the others.

**Cooperative test: two cars, one tunnel.** It asks whether people need each other's observations, and it needs no network.

Two players share one ride. At the last stop A carried the stool from the workshop into the living car. B was outside and does not know. Now A works in the living car and B in the workshop, and the lights go out. Afterwards a stool stands in the workshop, in its usual place. B finds nothing odd, because it always stood there. A finds nothing odd, because the stool is still beside them. Only together do they know that there are two. They have one flare and 25 seconds.

Run it with the present build on two screens, or with printed pictures of both cars, six pairs. As a comparison let both sit in the same car. It works if at least four pairs tell each other what they saw before anyone acts, and if separated pairs talk more than pairs in one car. If one player simply walks over and decides alone, cooperation needs a stronger reason than observation.

## What to watch in the next playtest

Say nothing, record the screen, write down times.

1. How many seconds until they set a course, and what do they press before that?
2. At what warmth do they turn back on the first trip?
3. Do they look at the clock on the route table, and does it change where they go?
4. After the tunnel, what do they do first?
5. Do they start a second run within 30 seconds, and go somewhere else first?
