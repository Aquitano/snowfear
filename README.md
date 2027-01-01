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

Everybody needs the same build. You need no account.

Choose "With friends", then "Invite friends". On the website, choose "Copy link". If you opened the HTML file, choose "Copy code". The desktop game copies a code for you. Send the invite to up to three friends.

In a browser, open the link and choose "Join". You can also choose "With friends", then "Join friends", paste either a link or a code and choose "Join". On desktop, copy the link or code before you choose "With friends" and "Join friends". The title page shows who's here. The host starts the round.

Whoever has the code can join, so send it only to people you want in your game.

To play again without sending a code, the host and each interested guest choose "With friends" and "Remember crew" in the lobby. Wait for "Crew saved" on both computers. Next time, go to "With friends" and "Saved crew". One chooses "Open to crew" and the others pick that friend's train. [docs/coop.md](docs/coop.md) has the rules for playing together and gives a few things away.

## Controls

| Key | What it does |
| --- | --- |
| WASD or arrow keys | Walk. At a stop, walk through the yellow stripes to get on or off any car. A + W boards and D + S steps out in the overhead view. |
| Mouse | Aim |
| + or - | Make the cursor larger or smaller |
| F11 | Whole screen, or a window again. Not in a browser, which has its own. |
| E | Use what the pointer is on, or what you stand beside: search, break open, throw in coal or pieces, open, shut, pull. Hold it to go on. In lists it takes the row. |
| Left button | The weapon in your hand. While you place something, put it down. |
| Right button | Strike with the bar. Click when somebody flashes to throw them off their feet. While you place something, take it back. |
| Q | Build: what you put up yourself. With the pointer on something of yours, move it |
| F | Throw a flare at the pointer. Land it by a red burner to heat a shelter. |
| V | Switch between the overhead view and first person. In a browser, click the game to capture the mouse when prompted. |
| SPACE | Dash. At a striped doorway, press once to step across. The diamond marks your landing. When the other train pulls alongside, jump across or back from the open side. |
| G | Hold for the map of the stop. Gold marks the next objective, and green marks optional machinery. The clock keeps running. |
| C | Use your field tool ashore. Each crew member gets one charge per stop. |
| X | Swap between tools found in expedition cases. |
| H | Whistle from aboard at a stop. Calls friends back to the nearest door and draws nearby creatures to the train. |
| R | Load the gun. While you place something, turn it. |
| 1, 2, 3 | Weapons |
| TAB | Pack |
| M | Sound on or off |
| ESC | Pause, or one page back |

“Settings” on the title and the pause page has the loudness of each kind of sound, how fast the mouse turns the view, the window, the field of view, the screen shake, and the keys above. ESC, F11, + and -, the arrow keys and the left and right mouse buttons stay as they are. Click a key there and press another one, which may also be a button at the side of the mouse. If something else has it, the two swap. The game remembers all of it.

In the menus, click a row or use W and S to move between rows. A and D move across icons. Press ENTER to choose.

![The village in first person. A traveller with a scattergun follows the road between log cabins towards the station clock.](docs/first-person.png)

## Beyond the platform

Follow the service road by the last car or hold **G**. Each of the 21 stops opens into a second district. Work the controls at its landmark and look for the gold case. The first case in the Works, the woods, the Waste and the ice gives you a field tool and a plan for a machine. Press **Q** aboard and hang it between two windows. Each district leaves a stamp in **Trophies → Stamp book**. In the Nuclear facility, walking into an unlocked pressure door opens it. Use **E** to bar one behind you or open it again.

The [field guide](docs/expeditions.md) covers the stops, their machinery and the reactor.

## Build it yourself

You need [mise](https://mise.jdx.dev) and a C compiler. On Windows that is the C++ Build Tools of Visual Studio, on a Mac the command line tools of Xcode, on Linux gcc or clang. mise installs Rust and the other tools. The models, light, sound, connection and updates come from `game-kit`, a private repository, so you also need access to that.

```sh
mise trust
mise install
mise run play
```

- `mise run check` checks the formatting, runs the lints, and runs the tests, which play the game without a window.
- `mise run web` builds a standalone `dist/snowfear.html` and a website in `dist/site/`. Open the file in a browser with WebGL 2, or publish the contents of `dist/site/` together over HTTPS. The website downloads Tailcat the first time you use co-op.
- `mise run play-debug` and `mise run web-debug` add a page for trying anything out. Press T during a round. For a solo tour, choose a destination on the title page or press **4** for the Nuclear facility or **5–9** and **0** for the six lands. Repeat the number to move on. **G** shows the map and tour keys. **I** visits the first street. **J** visits the shelters. At the plant, use **I** for the wheel, gate and turbine and **J** for the cooling pumps. **U** takes you back aboard with the four plans and building materials. **L** rides the train into this stop again. **B** visits the branch bosses. **N** changes the light, **O** hides the instruments and **K** loads and recharges the field tools. **F** on the title page, or **P** during a tour, flies over the maps through walls while the creatures stand still: **Q** and **E** go to the map before and after, **R** shows more of it, and **P** lands. Tour runs leave progress untouched.

A game you build yourself never looks for updates.

### Property tests

Run `cargo test --locked properties` to try different supplies, skill levels, routes and key presses without opening a window. Some cases play whole frames with several players. The tests also check shots at the edges of open doors.

For a longer run that always tries the same cases, use `mise run properties`. Set `PROPTEST_RNG_SEED` to another number to try others.

If a rule fails, `proptest` tries smaller examples and prints one that still fails. It saves the seed under `proptest-regressions/` to try again on the next run.

## How it is made

The game is written in Rust with [Bevy](https://bevy.org). When people play together, every computer runs the whole game and sends the others only what its player presses. [docs/coop.md](docs/coop.md) explains what a new rule has to respect because of that.

- [docs/playtest.md](docs/playtest.md) has all rules and numbers. It gives everything away, so play first.
- [docs/performance.md](docs/performance.md) says what a frame costs and how to measure it.
- [docs/updates.md](docs/updates.md) says how to release a version and how the game updates itself.
- [assets/README.md](assets/README.md) explains the pictures.
- [assets/sound/SOURCES.md](assets/sound/SOURCES.md) names every recording. All recordings are in the public domain.

Created in [T3 Code](https://t3.codes).
