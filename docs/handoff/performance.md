# Performance, the night of round 6

What Thomas said: it mostly ran very well, but there were drops, when upgrading something and whenever another program on his computer was busy.

## How it is measured
`src/playthrough/measure.rs` plays the whole game without a window, always in the same way: the same country, the same people, the same keys. It only builds with `--features measure`, so nobody else pays for it.

    cargo test --profile measure --features measure costs_of -- --ignored --nocapture
    cargo test --profile measure --features measure late_frames -- --ignored --nocapture

- `costs_of` counts processor time and not the clock, takes the smallest number of several plays for each frame, and hands everything that is drawn to a graphics card that does nothing. `SPLIT=1` says which systems the time goes to.
- `late_frames` counts the clock, with `LOAD=16` threads beside it that never rest. That is the other program on his computer.
- `pictures_of` saves the same moments of each scene, for a comparison pixel by pixel. It needs `CARD=1`.
