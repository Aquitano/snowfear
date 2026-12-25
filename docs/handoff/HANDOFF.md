# Snowfear handoff, 2026-12-25 02:10

Read this first, then `decisions.md` and `next-round.md` beside it. Nothing is merged into `main`.

## Where it stands
Round 1 (`round1.md`) is finished on `proto/merged`: all seven points, one review by a fresh agent, its findings fixed, 94 tests pass, clippy is clean. Thomas has not played this version yet. The last one he played is `aa5407f`.

It was played in a browser with the mouse: opening, first coal, out by the door, crate, scrap, a fight with the bar, home, workbench laid out and filled, scattergun laid out from the page and filled, a plant moved, the other train coming alongside, death, the next round, route, pause and pack pages.

What that playing changed on top of the brief:
- Hands and bar reach 2.6 tiles, never through a wall. Before, things that touched the player were "too far away", and the bar missed what was outlined.
- The instruments stay when the fire goes out at the first stop.
- The page for returning players waits until the first coal has woken the train.
- A click anywhere begins again on the last page. The frost of the last death is gone by then.
- The route page shows how rich a stop is as blocks.

## Next steps
1. Thomas plays it. Build: `mise run web`, one file, `dist/snowfear.html`.
2. Then `next-round.md`, which he has approved. First only car 2 as a cold car.

## Working on it
    mise trust && mise install
    mise run play      # desktop
    mise run web       # dist/snowfear.html, 5 minutes
    mise run check     # formatting, lints, tests

For looking at things use `tools/fastweb.sh` (half a minute once it is warm) and `tools/live.mjs`, which is explained at its top. `tools/shoot.sh` plays the desktop version and needs a Docker image that is not in the repository.

Other branches on GitHub: `exp/wreck` and `exp/trust` (experiments), `art/people-paint` (the finer pictures).

## To remember
- He does not want to know creatures or surprises. No pictures of them, and `docs/playtest.md` is a spoiler.
- Not checked by anybody: the sounds by ear, the frame rate on a real graphics card, how a found chair feels to set down (tests cover it, and a plant was moved in the browser). Two players do not work in any version.
- Whoever stands still when the other train comes dies within about 15 seconds. That is meant, but watch whether it is too fast for him.
- Astra had no image or sound generator on hephaestus.
