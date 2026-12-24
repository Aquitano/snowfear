<img src="assets/icon.svg" width="64" height="64" alt="">

# snowfear

Created in [T3 Code](https://t3.codes).

You drive a train across a frozen country, and there is another train behind you. It does not stop. You feed the fire by hand, get out for coal and wood while the clock runs, and build the train you need for the moment it pulls up beside you. Then you climb over and take it apart, car by car.

This is a playable prototype for one person. A round lasts 15 to 25 minutes. When you die, the round is over, and the next one remembers who you were. Read [docs/playtest.md](docs/playtest.md) only after your first round, because it gives away what happens.

## Run it

You need [mise](https://mise.jdx.dev). You also need a C compiler: on Windows the C++ Build Tools of Visual Studio, on a Mac the command line tools of Xcode, on Linux gcc or clang. mise installs Rust and the other tools from `mise.toml`.

```sh
mise trust
mise install
mise run play
```

`mise run web` builds `dist/snowfear.html`. It is one file that opens in any browser with WebGL 2, without a server.

`mise run check` checks the formatting, runs the lints and plays the game without a window.

## Controls

| Key | What it does |
| --- | --- |
| WASD or arrow keys | Walk |
| Mouse | Aim |
| Left button | Shoot. At the stove, a blueprint or a bench: throw in the next piece. Hold it for more. |
| Right button | Swing the bar. Outside, everything that holds something opens this way. |
| E | Use what is in front of you |
| SPACE | Dash |
| R | Load the gun. Turns what you are about to put down. |
| X | Next gun |
| F | Light a flare |
| B | Aboard: draw something new, or move what is in front of you |
| Q | Drop the bag, or cancel |
| M | Sound on or off |
| ESC | Pause, or close a page |

On the title page, 2 starts in the middle of a round and 3 right before its end.
