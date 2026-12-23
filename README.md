<img src="assets/icon.svg" width="64" height="64" alt="">

# snowfear

Created in [T3 Code](https://t3.codes).

You live on a train that crosses a frozen country, alone or with a friend. You choose where it stops, get out, and carry back what you can before the cold gets you.

This is a playable prototype. A run should take 10 to 15 minutes. Read [docs/playtest.md](docs/playtest.md) only after your first run, because it gives away what happens.

## Run it

You need [mise](https://mise.jdx.dev). On Linux you also need a C compiler. mise installs Rust and the other tools from `mise.toml`.

```sh
mise trust
mise install
mise run play
```

`mise run web` builds `dist/snowfear.html`. It is one file that opens in any browser with WebGL 2, without a server.

`mise run check` checks the formatting, runs the lints and plays the game without a window, alone and with two.

## Controls

| Key | What it does |
| --- | --- |
| WASD or arrow keys | Walk |
| E | Use what is in front of you. Hold it to search or pry. |
| SPACE | Hit |
| F | Light a flare outside. Aboard, hold it to something. |
| R | Light a fire can and set it down, outside only |
| G | Set a bell line in front of you, outside or aboard. E takes it up again. |
| Q | Drop the last thing you picked up |
| ESC | Pause, or close a menu |

The bottom of the screen shows what the keys do with the thing in front of you.

A gamepad works too: stick or D-pad to walk, A to use, X to hit, Y for a flare, RB for a fire can, LB for a bell line, B to drop, START to pause.

## Two players

Press C on the title page, or Y on a gamepad. Both of you play on one screen, which splits when you walk apart. Amber sits on the left, Teal on the right.

| | Amber | Teal |
| --- | --- | --- |
| Walk | WASD | Arrow keys |
| Use | E | L or Enter |
| Hit | SPACE | K |
| Drop | Q | P |
| Flare | F | O |
| Fire can | R | I |
| Bell line | G | U |

The first gamepad belongs to Teal and the second one to Amber, and the keys keep working. A gamepad that loses its connection comes back to the same player. The screen always shows the buttons of whatever you used last.

You share the train and what is stored in it. Warmth, bag and belt are your own. Half of the things in the train are not yours, so ask before you burn one. The rest is in [docs/coop.md](docs/coop.md), which gives everything away, so play first.

## Start again

When a run ends, press E twice for a new one. To give up earlier, press ESC and pick Start over.
