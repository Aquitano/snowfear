<img src="assets/icon.svg" width="64" height="64" alt="">

# Snowfear

You drive an old train across a frozen country. One coal fire gives it warmth, speed and power. You choose a stop, go out into the cold, break things open, fight, carry home what you find, and build the next machine or weapon with it. Now and then another train finds you.

You can play alone or with up to three friends, each on their own computer. The game is a prototype, and it is hard.

![A traveller in a furry hat sits between two open train cars. One has a burning stove, the other a hospital bed and a glowing radiator. Snow, a frozen lake and rusty wrecks lie around the train.](docs/screenshot.png)

## Download

- [Windows](https://github.com/Aquitano/snowfear/releases/latest/download/Snowfear-windows.zip)
- [Mac with an Apple chip](https://github.com/Aquitano/snowfear/releases/latest/download/Snowfear-mac.zip)

Unpack the zip file before you open the game. When there is a new version, the title page offers it, and one click installs it.

Windows and macOS warn you the first time, because nobody has paid them to vouch for this game. On Windows, click "More info" and then "Run anyway". On a Mac, move Snowfear to Applications and open it once. Then go to System Settings, Privacy & Security, and click "Open Anyway".

## Play with friends

Everybody needs the same version. One of you chooses "With friends" and "Invite friends". The game copies a code, which you send to the others in any chat. They copy it and choose "Join friends". You need no account.

Whoever has the code can join, so send it only to people you want in your game. [docs/coop.md](docs/coop.md) has the rules for playing together and gives a few things away.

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
| M | Sound on or off. The title and the pause page have a row for how loud it is. |
| ESC | Pause, or one page back |

In the menus, click a row, or move with W and S and press ENTER.

## Build it yourself

You need [mise](https://mise.jdx.dev) and a C compiler. On Windows that is the C++ Build Tools of Visual Studio, on a Mac the command line tools of Xcode, on Linux gcc or clang. mise installs Rust and the other tools.

```sh
mise trust
mise install
mise run play
```

- `mise run check` checks the formatting, runs the lints, and runs the tests, which play the game without a window.
- `mise run web` builds `dist/snowfear.html`, one file that runs in any browser with WebGL 2. You can only play alone there.
- `mise run play-debug` and `mise run web-debug` add a page for trying anything out. Press T during a round.

A game you build yourself never looks for updates.

### Pull request reports

The `check` workflow adds a comment to each pull request and updates the link on new commits. Sign in to GitHub, download `snowfear-report.html` and open it in a browser. The report works offline. The file lasts as long as GitHub keeps the workflow artifact.

The workflow summary has a comparison you can expand on GitHub. The full report compares the ordinary Rust suite by test name against the exact base commit. It uses cached results from main or runs the base tests in a separate checkout. If the base run is unavailable the report leaves that column blank.

The job also reruns the property tests twice, first with saved inputs and then with seed `51226`. Open a row for the source and a command to repeat the test. A failing suite still produces a report, and the check stays red.

To make a report locally, run `node tools/report/run.mjs` with Node.js 22 or newer and the usual Rust setup. Open `target/snowfear-report.html`. Run `node --test tools/report/*.test.mjs` to test the reporter and the PR comment.

### Property tests

Run `cargo test --locked properties` to try different supplies, skill levels, routes and key presses without opening a window. Some cases play whole frames with several players. The tests also check shots at the edges of open doors.

For a longer, repeatable run, set the number of cases per test and the random seed.

```sh
PROPTEST_CASES=512 PROPTEST_RNG_SEED=51226 cargo test --locked properties
```

If a rule fails, `proptest` tries smaller examples and prints one that still fails. It saves the seed under `proptest-regressions/` to try again on the next run.

## How it is made

The game is written in Rust with [Bevy](https://bevy.org). When people play together, every computer runs the whole game and sends the others only what its player presses. [docs/coop.md](docs/coop.md) explains what a new rule has to respect because of that.

- [docs/playtest.md](docs/playtest.md) has all rules and numbers. It gives everything away, so play first.
- [docs/performance.md](docs/performance.md) says what a frame costs and how to measure it.
- [docs/updates.md](docs/updates.md) says how to release a version and how the game updates itself.
- [assets/README.md](assets/README.md) explains the pictures.
- [assets/sound/SOURCES.md](assets/sound/SOURCES.md) names every recording. All recordings are in the public domain.

Created in [T3 Code](https://t3.codes).
