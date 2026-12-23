<img src="assets/icon.svg" width="64" height="64" alt="">

# snowfear

Created in [T3 Code](https://t3.codes).

You live on a train that crosses a frozen country, alone or with a friend. You choose where it stops, get out, and carry back what you can before the cold gets you.

This is a playable prototype. You start with a stove and an empty car, and build the rest. If everybody dies, the run is over and the next one starts from nothing. Read [docs/playtest.md](docs/playtest.md) only after your first run, because it gives away what happens.

## Run it

You need [mise](https://mise.jdx.dev). You also need a C compiler: on Windows the C++ Build Tools of Visual Studio, on a Mac the command line tools of Xcode, on Linux gcc or clang. mise installs Rust and the other tools from `mise.toml`.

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
| Q | Drop the last thing you picked up |
| B | Aboard, build something or move what is in front of you. R turns it, E puts it down, Q cancels. |
| ESC | Pause, or close a menu |

The mouse works too, together with the keys, as long as you play alone. Point at a thing in reach to see what you can do with it. Click any thing to walk there and use it, or hold the button on open ground to walk. The right button hits.

The bottom of the screen shows what the keys do with the thing in front of you, or with the one you point at. A key that shows works at that moment. Only a grey one does nothing but tell you why.

## With a friend

Each of you opens the game in your own window, on your own computer. You need the desktop version, and both of you the same one.

1. One of you presses H on the title page. The game gets a code and copies it.
2. Send the code to the other one in any chat.
3. The other one copies it and presses J.

When both are there, E begins for both. Whoever hosts is Amber, the other one is Teal.

The connection runs over tailcat, which is built into the game. [tailcat](https://github.com/tailscale/tailcat) is a tool by Tailscale. The game uses [its Rust version](https://github.com/spullara/tailcat-rs), which somebody else makes and calls experimental. It needs no account and no server. It connects the two computers directly if their networks allow that, and otherwise goes through relays that Tailscale runs for free. The code works like a password: it is new every time, and only the first one who uses it gets in.

You share the train and what is stored in it. Warmth, bag and belt are your own. Half of the things in the train are not yours, so ask before you burn one. The rest is in [docs/coop.md](docs/coop.md), which gives everything away, so play first.

## Start again

When a run ends, press E twice for a new one. To give up earlier, press ESC and pick Start over.
