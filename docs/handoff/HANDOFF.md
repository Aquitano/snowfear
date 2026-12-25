# Snowfear handoff, 2026-12-25 evening

Read this first, then `round3.md`, `round2.md` and `decisions.md` beside it.

## Where it stands
Round 3 (`round3.md`) is merged on `proto/merged`: four more stops with an idea of their own, the station with a reward that exists only there, three more anomalies, hits that are seen and felt, a bag that empties with a sound for each thing, and a debug build with a page for trying everything out. How each of them plays is in `docs/playtest.md`.

Two fresh agents reviewed it (Opus, because the limit of GPT Sol was used up), one the new places and the lockstep, one combat, pages and builds. What they found is fixed. They did not see the last anomaly (`src/lying_fire.rs`), which came after.

`.github/workflows/desktop.yml` builds the game for Windows and for Macs with Apple chips on every tag that starts with v, compares the worlds that both compute, and makes a release with both files. On this Linux machine cargo-zigbuild builds the Windows version too: `mise x zig@0.17.1 github:rust-cross/cargo-zigbuild@0.25.1 -- cargo-zigbuild zigbuild --release --target x86_64-pc-windows-gnu`.

## Next steps
1. Thomas plays it with friends. A round is for two.
2. Balance of everything new: only tests and short looks so far, nobody has played it for long.
3. Not decided: how the intro becomes better still, and whether E stays for building.

## Working on it
    mise trust && mise install
    mise run play      # desktop
    mise run web       # dist/snowfear.html, 5 minutes
    mise run play-debug, web-debug   # with the page for trying things out: T
    mise run check     # formatting, lints, tests

For looking at things use `tools/fastweb.sh` (half a minute once it is warm) and `tools/live.mjs`, which is explained at its top. `tools/shoot.sh` plays the desktop version and needs a Docker image that is not in the repository.

Other branches on GitHub: `exp/wreck` and `exp/trust` (experiments), `art/people-paint` (the finer pictures).

## Found in review and left alone
- Below about 10 frames a second a second quick click can get lost.
- Stains in the train stay for the whole round and are not capped.

## What he said after playing on 2026-12-25
- A window that the wind opened behind his workbench could not be shut. Fixed: what one clicks is the shutter, and it wins over furniture.
- The walk felt very bad. It has 8 frames and a stride half as long again now (`assets/figures/paint`: `make.py`, then `make_strangers.py double driver`). He has not judged it yet.
- The intro is much better, but should become better still. Not decided how.
- E for building is a bit confusing, maybe only habit. Not decided.

## To remember
- He does not want to know creatures or surprises. No pictures of them, and `docs/playtest.md` is a spoiler.
- Not checked by anybody: the sounds by ear, the frame rate on a real graphics card, two players on two computers, a whole round from start to finish, and the other train played by hand since the four cars.
- Whoever stands still when the other train comes dies within about 15 seconds. That is meant, but watch whether it is too fast for him.
- He wants the round brass gauge for warmth. A thermometer with a heart was turned down at once.
- Astra had no image or sound generator on the build machine.
