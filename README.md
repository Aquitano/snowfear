<img src="assets/icon.svg" width="64" height="64" alt="">

# snowfear

Created in [T3 Code](https://t3.codes).

You drive an old train across a frozen country. One coal fire gives it warmth, speed and power. You choose a stop, go out into the cold, break things open, fight, carry home what you find, and build the next machine or weapon with it. Now and then another train finds you.

This is a playable prototype for one person with mouse and keyboard, or for two who each sit at their own computer. [docs/coop.md](docs/coop.md) says how that goes. A round lasts 20 to 30 minutes by design, which nobody has measured yet. When you die, the round is over, and the next one remembers who you were. Read [docs/playtest.md](docs/playtest.md) only after your first round, because it gives away what happens.

## Run it

You need [mise](https://mise.jdx.dev). You also need a C compiler: on Windows the C++ Build Tools of Visual Studio, on a Mac the command line tools of Xcode, on Linux gcc or clang. mise installs Rust and the other tools from `mise.toml`.

```sh
mise trust
mise install
mise run play
```

`mise run web` builds `dist/snowfear.html`. It is one file that opens in any browser with WebGL 2, without a server.

`mise run play-debug` and `mise run web-debug` (`dist/snowfear-debug.html`) build the game with a page for trying anything out: T in a round, or "Try things" on the pause page. It fills the stores, wins cars, goes to any stop and calls what one would have to wait for. On its title page 2 starts in the middle of a round and 3 shortly before the other train comes. It is for one player, nothing of it goes into the record, and the normal build does not have it.

`mise run check` checks the formatting, runs the lints and plays the game without a window.

## Release it

```sh
git tag v0.2.0 -m "What is new" && git push origin v0.2.0
```

GitHub then builds the game for Windows and for Macs with Apple chips, checks that both compute the same world, and puts both files on the release page of that tag (`.github/workflows/desktop.yml`). The games of your friends then offer the new version on their title page, once [docs/updates.md](docs/updates.md) has been set up.

## Controls

| Key | What it does |
| --- | --- |
| WASD or arrow keys | Walk |
| Mouse | Aim |
| + or - | Make the cursor larger or smaller. You can also click these keys on the Controls page. |
| E | Use what the pointer is on, or what you stand beside: search, break open, throw in coal or pieces, open, shut, pull. Hold it to go on. In lists it takes the row. |
| Left button | The weapon in your hand. While you place something, put it down. |
| Right button | Strike with the bar. While you place something, take it back. |
| Q | Build: what you put up yourself. With the pointer on something of yours, move it |
| F | Throw a flare at the pointer |
| SPACE | Dash. At a stop, step in or out through any car’s side door. When the other train pulls alongside, jump across or back from the open side. |
| R | Load the gun. While you place something, turn it. |
| 1, 2, 3 | Weapons |
| TAB | Pack |
| M | Sound on or off. How loud it is stands on the title and on the pause page, and the browser keeps it. |
| ESC | Pause, or one page back |

The title page is a list: click a row, or go up and down with W and S and take it with ENTER.

## Pictures of people

People come from `assets/figures`: one sheet for each of them, pictures of what they hold, and `figures.json` with the hand points and the names of the files. `by_person` in it has the hands and weapons of one person and comes before those for everybody. `assets/figures/paint` paints all of it. A run picks its person from the `people` that the notes name. One whose sheet is missing is left out, and one whose sheet cannot be read looks like the lineman. One pixel of a picture is one pixel of the world. The people are painted twice as large and halved by `small.py`, and the faces and marks are then set by hand from the drawings in `by_hand`.

A sheet has 19 columns (8 for the legs, 10 for the upper body, 1 lying dead), further ones if the notes give a `carry_walk` for the arms while walking, and 5 rows (down, down-right, right, up-right, up). The game mirrors the other three directions.

## Pictures of things

Everything on the pages, the cards, in the corner and in the quick slots comes from `assets/icons`. `assets/icons/paint.py` paints it: things are 24 by 24 pixels, weapons 48 by 24. They are shown at whole multiples only, so a place for one has to have its size.

## Pictures of what comes at you

This gives away what you will meet. `assets/figures/strangers` has one sheet for each creature and `strangers.json` with its cell, the place of its feet, and the frames of everything it does. The game draws any frame the notes name, so a longer walk or another wind-up needs no change in the code. `double` and `driver` hold the sheets of the people in another state, laid out like the originals. `assets/figures/paint/make_strangers.py` paints all of them.
