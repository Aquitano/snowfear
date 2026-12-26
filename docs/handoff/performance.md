# Performance, the night of round 6

What Thomas said: it mostly ran very well, but there were drops, when upgrading something and whenever another program on his computer was busy.

## How it is measured
`src/playthrough/measure.rs` plays the whole game without a window, always in the same way: the same country, the same people, the same keys. It only builds with `--features measure`, so nobody else pays for it.

    cargo test --profile measure --features measure costs_of -- --ignored --nocapture
    cargo test --profile measure --features measure late_frames -- --ignored --nocapture

- `costs_of` counts processor time and not the clock, takes the smallest number of several plays for each frame, and hands everything that is drawn to a graphics card that does nothing. `SPLIT=1` says which systems the time goes to.
- `late_frames` counts the clock, with `LOAD=8` threads beside it that never rest. That is the other program on his computer.
- `pictures_of` saves the same moments of each scene, for a comparison pixel by pixel. It needs `CARD=1`.

With two plays the average comes out the same within 5 %. The 99th percentile and the worst frame need `TIMES=5`, because this machine is a shared one and sometimes stops for some milliseconds.

## Before and after
Microseconds of processor time for each frame, all threads together, `TIMES=5`. Before is `proto/merged` at afb52ad.

| scene | average | 99th percentile | worst | average is faster by |
| --- | ---: | ---: | ---: | ---: |
| title | 12366 → 5872 | 15840 → 7137 | 15911 → 7440 | 2.11 |
| ride | 15448 → 6768 | 18098 → 8304 | 19141 → 9090 | 2.28 |
| fight at a large stop, four players | 13489 → 6865 | 18706 → 9657 | 19399 → 10537 | 1.96 |
| the other train alongside, four players | 20308 → 9466 | 24828 → 12659 | 26217 → 13950 | 2.15 |
| putting pieces into a machine, lifting it, putting it back | 15001 → 6247 | 19924 → 9329 | 21615 → 9880 | 2.40 |
| winning a car | 13494 → 5982 | 17642 → 8367 | 21315 → 11078 | 2.26 |
| opening and closing pages | 14549 → 6068 | 30277 → 9308 | 40589 → 16732 | 2.40 |
| arriving at a stop | 14924 → 6693 | 18036 → 9066 | 20627 → 12241 | 2.23 |
| entering a tunnel | 15893 → 7080 | 19309 → 8998 | 20818 → 9731 | 2.24 |

A frame has 16667 at 60 pictures a second. More of the time is on the main thread now, because it does what was spread over four others before. The render thread works beside it.

## What each change brought
Average of a frame, `TIMES=2`, all in the order of the commits.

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
| a piece lands in a machine, its last piece, winning a car, lifting and putting back | 25 to 43 ms, for `machine` 26.4 to 13.9 in the 99th percentile with this change alone | under 10 | all furniture of all cars was taken down and put up again. Now only what has changed |
| opening a page for the first time | 30 ms, with this change alone 29.8 to 16.3 | see `pages` | its plate was drawn in full resolution. Now it is drawn small and blown up |
| the first seconds after the start | 19 ms in one frame | gone | the recordings were decoded between the frames. Now a thread of its own does it, except in a browser |

## Other programs
Bevy waits for the last of its threads in every step of a frame. When another program holds up one of them, all wait. Now a frame needs two threads, and Windows and macOS are told to let them go first (`src/steady.rs`).

This machine had 25 to 30 busy programs on its 8 cores, so old and new played at the same time beside them. The middle frame of a ride took 21, 17 and 18 ms before and 17, 12 and 11 after. The longest frames did not get shorter, for on Linux nobody may go first without asking. The gain from going first can only be seen on Windows.

## Tried and taken out again
- One material for many sprites (bindless): drawing itself only takes 0.3 ms, and it is a risk on graphics cards that nobody here can test.
- Drawing without a thread of its own: the same processor time, but then both parts come one after the other.
- Drawing the plates and the noise in them with cheaper arithmetic: no difference.

## What looks different
Nothing that can be seen. At the title old and new are the same within one step of 255. In other scenes the flicker of the lamps is somewhere else, because it goes by the number of the thing.

Two things behave differently. A crate that is half broken stays half broken when something else is built, where it used to be whole again. And that something which is carried is drawn solid was chance before, and is fixed now. Its colour says it should be see-through, so somebody may have meant that.

## Not measured
- Real graphics cards, Windows and macOS. The Windows version compiles.
- What a window in the background does. Bevy then only draws 60 pictures a second by a timer, even on a faster screen. If the game stutters while another window is in front, look there first: `WinitSettings` in `src/main.rs`.
