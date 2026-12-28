# Performance

Before v0.4.0 the picture sometimes stopped for a moment, when somebody built something and whenever another program on the computer was busy. This is how that was measured and what changed.

## How it is measured
`src/playthrough/measure.rs` plays the whole game without a window, always in the same way: the same country, the same people, the same keys. It only builds with `--features measure`, so nobody else pays for it.

    cargo test --profile measure --features measure costs_of -- --ignored --nocapture
    cargo test --profile measure --features measure late_frames -- --ignored --nocapture

- `costs_of` counts processor time and not the clock, takes the smallest number of several plays for each frame, and hands everything that is drawn to a graphics card that does nothing. `SPLIT=1` says which systems the time goes to.
- `SCENES=reactor,lux` plays the extraction through the first vent, then the cinema projection under the streetlights. Both use the solo tour to land next to the controls. The measurements begin after the stop has loaded.
- `late_frames` counts the clock, with `LOAD=8` threads beside it that never rest. They stand for the other program.
- `pictures_of` saves the same moments of each scene, for a comparison pixel by pixel. It needs `CARD=1`.

With two plays the average comes out the same within 5 %. The 99th percentile and the worst frame need `TIMES=5`, because the machine it was measured on is shared and sometimes stops for some milliseconds.

## Before and after
Milliseconds of processor time for each frame, all threads together, `TIMES=5`. Before is v0.3.0. The scenes with a star need what is new in v0.4.0, so there it is commit 3c6cae8 without these changes. After is the same with them.

| scene | average | 99th percentile | worst | average is faster by |
| --- | ---: | ---: | ---: | ---: |
| title | 12.2 → 6.0 | 14.7 → 7.4 | 16.6 → 7.7 | 2.0 |
| ride | 14.6 → 6.9 | 17.2 → 8.3 | 17.7 → 8.9 | 2.1 |
| fight at the largest old stop, four players | 13.1 → 6.6 | 18.3 → 9.5 | 21.3 → 10.3 | 2.0 |
| the other train alongside, four players | 20.0 → 9.2 | 24.3 → 12.3 | 25.1 → 13.6 | 2.2 |
| putting pieces into a machine, lifting it, putting it back | 14.5 → 6.0 | 19.2 → 9.0 | 19.7 → 9.6 | 2.4 |
| winning a car | 13.1 → 6.1 | 17.6 → 9.0 | 18.7 → 10.5 | 2.1 |
| opening and closing pages | 13.3 → 5.8 | 22.6 → 11.0 | 32.9 → 17.9 | 2.3 |
| arriving at a stop | 15.1 → 6.9 | 18.8 → 9.3 | 21.2 → 11.0 | 2.2 |
| entering a tunnel | 16.3 → 7.6 | 23.1 → 10.9 | 27.2 → 16.5 | 2.1 |
| paying for an upgrade of the train * | 13.3 → 5.8 | 16.1 → 7.6 | 19.4 → 8.0 | 2.3 |
| fight at Camp 12, four players * | 13.3 → 6.6 | 18.3 → 10.1 | 27.7 → 11.8 | 2.0 |
| fight at the glasshouse, four players * | 12.4 → 6.6 | 18.9 → 10.9 | 20.1 → 14.0 | 1.9 |
| fight at the pit, four players * | 21.6 → 5.5 | 32.8 → 8.1 | 36.7 → 9.9 | 3.9 |

A frame has 16.7 at 60 pictures a second. More of the time is on the main thread now, because it does what was spread over four others before. The render thread works beside it.

## What each change brought
Average of a frame in microseconds, `TIMES=2`, in the order of the commits. This was measured before the new content of v0.4.0 was in.

| change | title | fight | what it was |
| --- | ---: | ---: | --- |
| before | 14068 | 13622 | |
| one thread plays, one draws | 9728 | 9053 | Bevy handed each of its 700 systems to one of four threads. In 300 frames the threads were woken 206000 times, now it is 8000 |
| only draw again what is new on the map of heights | 8251 | 8981 | the whole map was drawn again in every frame of a ride |
| smoke and clouds keep their material | 7716 | 9326 | each puff got a new material in every frame |
| look around lamps faster, send the others away once, look for walls only within reach | 7212 | 7895 | next to the other train the lamps took 3.8 ms, now 1.1 |
| look around in rows | 0.4 ms less on a ride | | |
| leave out what nothing uses of Bevy | | 7 % less | animation, gizmos and post processing ran along |

The other changes are about single slow frames:

| moment | before | after | cause |
| --- | --- | --- | --- |
| a piece lands in a machine, its last piece, winning a car, lifting and putting back | 25 to 43 ms, for `machine` 26.4 to 13.9 in the 99th percentile with this change alone | about 10 | all furniture of all cars was taken down and put up again. Now only what has changed |
| opening a page for the first time | 30 ms, with this change alone 29.8 to 16.3 | about 17 | its plate was drawn in full resolution. Now it is drawn small and blown up |
| the first seconds after the start | 19 ms in one frame | gone | the recordings were decoded between the frames. Now a thread of its own does it, except in a browser |

## Other programs
Bevy waits for the last of its threads in every step of a frame. When another program holds up one of them, all wait. Now a frame needs two threads, and Windows and macOS are told to let them go first (`src/steady.rs`).

`late_frames` for a ride of 479 frames, before and after in turns, on a machine that others used at the same time:

| busy threads beside it | middle frame in ms | frames over 16.7 ms |
| --- | ---: | ---: |
| only what others did | 30.6 → 10.1 | 450 → 125 |
| only what others did, later | 18.8 → 6.0 | 310 → 20 |
| 8 more, one for each core | 22.3 → 12.5 | 384 → 110 |
| 8 more, again | 19.6 → 11.9 | 311 → 103 |

The single longest frames did not get shorter under that load, about 90 to 430 ms in both. On Linux nobody may go first without asking, so the game waits for its core like everybody else. What going first brings can only be seen on Windows.

## Shaders
In software the light pass took about two thirds of all drawing in a fight outside, and about half of all drawing was the search for shadows of the sun and the moon. Those are rough numbers from a busy machine, and a real graphics card divides its time differently. Since then the ray towards the sun or moon ends where nothing is high enough to block it any more, and lights without the shadow of a figure do not look for one.

## Tried and taken out again
- One material for many sprites (bindless): drawing itself only takes 0.3 ms, and it could fail on graphics cards that we have not tested.
- Drawing without a thread of its own: the same processor time, but then both parts come one after the other.

## What looks different
Nothing that I could find in 40 pairs of pictures from 10 scenes. The flicker of the lamps is a little earlier or later, because it goes by the number of the thing, and those have shifted. With the unused parts of Bevy back in, old and new are the same at the title within one step of 255. Where two pixels lie at the same depth, another one of them can be in front.

Two things look or behave differently. A crate that is half broken stays half broken when something else is built, where it used to be whole again. And something which is carried is see-through now, as its colour says. Before it was solid at 60 pictures a second and flickered between both on faster screens.

## Not measured
- Real graphics cards, Windows and macOS. The Windows version compiles.
- What a window in the background does. Bevy then only draws 60 pictures a second by a timer, even on a faster screen. If the game stutters while another window is in front, look there first: `WinitSettings` in `src/main.rs`.

## For later
- With four players, passing the turn around takes 0.35 ms of each step (`take_turns` in `src/turns.rs`). It is the largest rule of its own that is left.
- A ride still copies the whole map of heights in every frame, about 1 ms.

## Least sure about
- `src/steady.rs`: its effect on Windows and macOS is not measured. If something is wrong there, take `SteadyPlugin` and `one_thread_for_frames` out of `src/main.rs`, and everything else stays.
- `arrange_belongings` in `src/room.rs`: what decides how a thing in the train looks has to be in `Fit`. If somebody adds something and forgets that, the thing keeps its old look until it changes in another way.
- The map of heights in `src/relief.rs` is the largest change. A test compares it with one that is drawn anew.

## Watch a sequence at game speed

To check the trip on foot, run `cargo test --locked walking_the_first_district -- --ignored --nocapture`. The walker follows the road to the switch and gold case, defends itself and walks home without dashing. It starts with the normal supplies and uses a flare for warmth if needed. The short check includes an extra run on the ice with seed 12. Set `STARTS=10` to try all six regions with seeds 7 through 16. The output shows arrival times and remaining warmth at each turn.

The ignored `record_tour` test saves 1280 × 720 pictures through the game renderer on Linux. It needs a Vulkan adapter or software driver. It steps the game at its usual 60 Hz and takes a picture every three steps, even if the host is slow. Capture adds work, so use the frame measurements above to assess speed.

```sh
mkdir -p target/frames
CARD=1 PICTURES=target/frames SCENES=core cargo test --locked --profile measure --features measure record_tour -- --ignored --nocapture
ffmpeg -framerate 20 -i target/frames/core-%03d.ppm -pix_fmt yuv420p -crf 15 target/frames/core.mp4
```

Choose one or more names separated by commas in `SCENES`. The six railway scenes are `pour`, `herd`, `wind`, `neon`, `sub` and `arc`. Other choices are `mill`, `saw`, `skater`, `drill`, `core` and `home` (the victory screen). Use `marks` to check the taller results panel with test rewards. Use `guides` to wake all six pathfinders, let them wait, then follow on foot with the ordinary movement keys. The `helmet` scene uses the first-person camera to follow the crane from the gantry into the fight. It starts with both pumps primed and records 200 frames. Use `STRIDE=10` to save just two pictures per second in a separate folder. A full capture of the core takes roughly 420 MiB. The `album` scene uses a temporary collection to show each page with all stamps visible. `table` goes through the route table: early, in the middle of a round, with a boss, before the plant, as a whole, and the ride after choosing. `stops` marks each place on it once. `streets` captures the approach on foot to all 21 buildings near the platforms. `workshop` shows the map guide, build menu and the machines installed in the first two cars. `plant` uses the tour keys to visit and operate the gate, turbine and pumps. `departure` takes stills in the opening of a normal journey. `roads` follows the route from the train into the first district of each land. `freight` shows each of the 21 offices. `cases` opens each district’s drawer and takes a picture on both sides of the catch releasing. `salvage` visits all 21 pieces of striped equipment at night and takes a picture before and after the crowbar strike. `passing` checks the other train in the opening. `ambush` checks its approach in a chase, then clears the attackers for two jumps beside the lever. `boarding` walks across the second step in both directions. `coaches` checks all four carriage doors in a snowstorm, at night under power and in the afternoon. `shelters` shows one of each kind of workshop, first frozen and again after you light it with a flare. `parcel` follows one dispatch from Pitchwood. `duel` keeps the controls and gauges visible through extraction and a full fight against the Custodian. It primes both pumps, switches off protection, puts down the case and plays the fight with the same keys as the headless test. Allow 1.3 GB for its 470 frames.
