<img src="assets/icon.svg" width="64" height="64" alt="">

# snowfear

Created in [T3 Code](https://t3.codes).

You live on a train that crosses a frozen country. You choose where it stops, get out, and carry back what you can before the cold gets you.

This is a playable prototype. A run should take 10 to 15 minutes. Read [docs/playtest.md](docs/playtest.md) only after your first run, because it gives away what happens.

## Run it

You need [mise](https://mise.jdx.dev). On Linux you also need a C compiler. mise installs Rust and the other tools from `mise.toml`.

```sh
mise trust
mise install
mise run play
```

`mise run web` builds `dist/snowfear.html`. It is one file that opens in any browser with WebGL 2, without a server.

`mise run check` checks the formatting and runs the lints.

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

The mouse works too, together with the keys. Point at a thing to see what you can do with it. Click it to walk there and use it, or hold the button on open ground to walk. The right button hits.

The bottom of the screen shows what the keys do with the thing in front of you, or with the one you point at.

## Start again

When a run ends, press E twice for a new one. To give up earlier, press ESC and pick Start over.
