# Snowfear handoff, 2026-12-25 16:00

Read this first, then `round2.md` and `decisions.md` beside it.

## Where it stands
Round 2 (`round2.md`, Thomas's 13 points nearly in his words) is built and merged on `proto/merged`: interface, sounds, walls, four cars that heat wins, stops with visitors, short rides with rest, and two players again. Two fresh agents reviewed it, one the game and one the part for two, and what they found is fixed. 142 tests pass, clippy is clean. GPT Sol was meant to review the part for two, but the limit was used up, so Opus did.

Played in a browser with the mouse: opening, first coal, a stop, bag and crate, BUILD, route, fire dying under way, winning the Armoury, a whole rest. Two real windows on one machine met by code, stoked and walked.

Measured with bots (`cargo test how_the_bots`, `how_hard`, `cars_eat`, each with `-- --ignored --nocapture`): the numbers are in `docs/playtest.md`.

## Next steps
1. Thomas plays it, alone in `dist/snowfear.html`, with a friend in the desktop version.
2. He decides on `tailcat-rust` (in place of `tailcat`, which brought about thirty known alerts): it is days old and by somebody unknown, but clean as far as we looked. Its version is pinned.
3. Not decided: how the intro becomes better still, and whether E stays for building.

## Working on it
    mise trust && mise install
    mise run play      # desktop
    mise run web       # dist/snowfear.html, 5 minutes
    mise run check     # formatting, lints, tests

For looking at things use `tools/fastweb.sh` (half a minute once it is warm) and `tools/live.mjs`, which is explained at its top. `tools/shoot.sh` plays the desktop version and needs a Docker image that is not in the repository.

Other branches on GitHub: `exp/wreck` and `exp/trust` (experiments), `art/people-paint` (the finer pictures).

## Found in review and left alone
- Keys 2 and 3 on the title start test rounds, and those count too. The tests use them.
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
