# Snowfear handoff, 2026-12-25 00:15

Read this first, then `round1.md`, `next-round.md` and `decisions.md` beside it. Nothing is merged into `main`.

## Where it stands
Thomas played the main version on the evening of 2026-12-24 and likes it ("something we can actually work with"). One round of fixes from his playtest is being built. He plays that next. After that comes `next-round.md`, which he has approved.

## On another machine
Branches on GitHub: `proto/merged` (the main version, work goes on here), `exp/wreck` and `exp/trust` (the two experiments), `art/people-paint` (the finer pictures and the preview pages).

    git fetch && git switch proto/merged
    mise trust && mise install
    mise run play      # desktop
    mise run web       # one HTML file, dist/snowfear.html
    mise run check

The version the owner has played is commit `aa5407f`, for building it again. `q`, `../tools/cargo.sh`, `../play` and `../t3-...` below exist only on hephaestus, use cargo and mise directly. `tools/browse.mjs` needs the path of a Chrome or Chromium of that machine near its top, `tools/shoot.sh` needs a Docker image that is not in the repository.

## The round in progress
Brief: `round1.md`, seven points. Branch `proto/merged`, checkout `../t3-7a0a3cfe-b5ca91c5ef328024`, last commit `7a9cfec`, marked wip.

State by the agent that built it. `06ffa4d` compiles, clippy clean, 89 tests pass. `7a9cfec` on top probably does not compile its tests: `src/playthrough.rs` seems to lack the import of `TRAIN_WIDTH`.

1. Controls: built. Reach and side door are fixed only in the wip commit, the door change was never compiled.
2. One crafting page: done as a grid of icons without scrolling. Not used in the browser yet.
3. Building with rising sounds: built, not played in the browser.
4. Bag no longer lands on the floor: built, not played in the browser.
5. New opening: done, seen in the browser up to the first coal thrown in with the mouse.
6. Harder fights: done. In 16 bot runs half the warmth left on average, 1.2 damaged machines, one death.
7. New pictures and icons (`art/world-pixels`, `4e1017d`): merged and seen in the game.

Why his chair could not be set down: only about a third of the pointer positions in a half full car accepted it, left click did nothing and right click struck. Now under 10 % are refused. The glitch: while the button was down the aim was dropped, so the preview jumped, and it hung two tiles beside the pointer.

`dist/snowfear.html` in that checkout is from 00:06, before those two fixes. Do not give it to Thomas.

## Next steps
1. In the checkout: add the missing import, `q ../tools/cargo.sh clippy`, then `test`. Finish what is open in `round1.md`.
2. Build: `q flock ../tools/lock mise run web`.
3. Play the file in the browser with the mouse as he will: opening, first coal, out by the door, open a crate, lay out the workbench, fill it, make the nailer, set down a found chair, lay out the scattergun. Tool: `bun ../tools/browse.mjs`, explained at its top.
4. One review round by a fresh agent over `aa5407f..HEAD`, `src` and `build.rs`.
5. Copy the file to `snowfear-main.html` here and send him the link.
6. When he has played it: `next-round.md`, first only car 2 as a cold car.

## To remember
- He does not want to know creatures or surprises. No pictures of them, and `docs/playtest.md` is a spoiler.
- Not checked by anybody: the sounds by ear, frame rate on a real graphics card. Two players do not work in any version.
- Astra has no image or sound generator on this machine.
- Older prototypes (`proto/wild-*`, `proto/one-boiler*`, `feat/build-your-train`) are only on hephaestus and not needed.
