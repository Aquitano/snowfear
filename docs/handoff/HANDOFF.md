# Snowfear handoff, 2026-12-25 02:10

Read this first, then `decisions.md` and `next-round.md` beside it. `main` and `proto/merged` are the same.

## Where it stands
Round 1 (`round1.md`) is finished on `proto/merged`: all seven points, two rounds of review by fresh agents, their findings fixed, 95 tests pass, clippy is clean. Thomas has not played this version yet. The last one he played is `aa5407f`.

It was played in a browser with the mouse: opening, first coal, out by the door, crate, scrap, a fight with the bar, home, workbench laid out and filled, scattergun laid out from the page and filled, a found chair, lantern and picture set down, the other train coming alongside, death, the next round, route, pause and pack pages.

What that playing changed on top of the brief:
- Hands and bar reach 2.6 tiles, never through a wall. Before, things that touched the player were "too far away", and the bar missed what was outlined.
- The instruments stay when the fire goes out at the first stop.
- The page for returning players waits until the first coal has woken the train.
- Once somebody is dead no page opens any more. Giving up in that moment lost the round from the record.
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

## Found in review and left alone
- Giving up in the pause page does not count the round, for the skin and gun of the train behind either. Thomas decides.
- Keys 2 and 3 on the title start test rounds, and those count too. The tests use them.
- Below about 10 frames a second a second quick click can get lost.
- The bar has no wall check of its own, so it can hit what stands right behind a wall.
- Stains in the train stay for the whole round and are not capped.

## What he said after playing on 2026-12-25
- A window that the wind opened behind his workbench could not be shut. Fixed: what one clicks is the shutter, and it wins over furniture.
- The walk felt very bad. It has 8 frames and a stride half as long again now (`assets/figures/paint`: `make.py`, then `make_strangers.py double driver`). He has not judged it yet.
- The intro is much better, but should become better still. Not decided how.
- E for building is a bit confusing, maybe only habit. Not decided.

## To remember
- He does not want to know creatures or surprises. No pictures of them, and `docs/playtest.md` is a spoiler.
- Not checked by anybody: the sounds by ear, the frame rate on a real graphics card. Two players do not work in any version.
- Whoever stands still when the other train comes dies within about 15 seconds. That is meant, but watch whether it is too fast for him.
- Astra had no image or sound generator on the build machine.
