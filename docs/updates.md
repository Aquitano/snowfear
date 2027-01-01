# Updates

## Release a version

```sh
git tag -a v0.4.2 -m "What is new" && git push origin v0.4.2
```

A Mac at GitHub builds the game for Windows and for Macs, because it is about six times as fast as the Windows computers there. A real Windows and a real Mac then try what it built: both have to compute the same world and to replace a running program. Then it signs a short file, `latest.json`, and publishes it with both zip files on the release page of the tag.

Every game asks for that file when it starts. If there is something newer, "Update to 0.4.2" stands on top of the title page. A click loads it, and the game starts again as the new version. What it remembers of the last rounds and how loud it is stay. How loud each kind of sound is and whether the picture shakes also lie in a small file, `Snowfear/sound.txt` in the folder for settings of the system (`%APPDATA%`, `~/Library/Application Support` or `~/.config`). `SNOWFEAR_SOUND=off`, `low`, `normal` or `loud` sets the loudness for one start and then writes nothing into that file. Only an update hands it over for good. If the game stops on its own, the reason lies in `crash.txt` in the same folder.

- Only tags like `v0.4.2` reach the players. Each number goes up to 255. A tag like `v0.4.2-try` makes a release too, but GitHub marks it as a pre-release and no game offers it.
- The number has to go up. The workflow stops if it does not.
- A game that you build at home has no version and never asks. The title page shows the last release before it, like `0.6.0 dev`.
- If two people with different versions call each other, both read who has to update. The older one gets the row on the title page.
- Versions up to 0.4.0 cannot update themselves. Whoever has one loads a newer one by hand, once.

## The key

The game only takes an update that the right key has signed. The private half is the secret `UPDATE_KEY` of this repository, the public half is in `assets/update-key.txt`. Whoever has the private half and can write to the releases can give every player any program.

If it is lost or stolen, make a new one and release. The games out there only know the old key, so everybody has to load that one version by hand.

```sh
(umask 077 && openssl genpkey -algorithm ed25519 -out ~/snowfear-update-key.pem)
gh secret set UPDATE_KEY < ~/snowfear-update-key.pem
openssl pkey -in ~/snowfear-update-key.pem -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \n' > assets/update-key.txt
```

This needs the `openssl` of Linux, because the one of a Mac may not know this kind of key. Keep the file in a password manager and delete it here.

## If a release is bad

1. Take it away, so nobody else gets it. Then look which one GitHub calls the latest now. It has to be the one before.

   ```sh
   gh release delete v0.4.2 --yes
   gh release view --json tagName --jq .tagName
   ```

   If it names another one, say which it is with `gh release edit v0.4.1 --latest`.

2. Whoever has it already needs a higher number. Either repair it and release `v0.4.3`, or give the last good one a new number. That builds the old code again:

   ```sh
   git tag -a v0.4.3 -m "Back to 0.4.1" "v0.4.1^{}" && git push origin v0.4.3
   ```

   This works back to 0.4.1, the first version that can update itself.

A new version that does not start at all is never put in place, because the old one tries it first. If one starts but breaks before its title page has been there for 10 seconds, the old game is still in a folder beside the new one that begins with `.snowfear-update-`. On Windows it is called `old.exe`: delete `Snowfear.exe`, move `old.exe` out of the folder and call it `Snowfear.exe`. On a Mac `Snowfear.app` in the folder is the old one. The good one can also be loaded by hand from the release page.

## Check it once

Only a real Windows PC and a real Mac can show this.

1. Load a release with a browser and open it. Its number is on the title page.
2. Release the next one, close the game and open it again.
3. Is the update offered? On a Mac, press it once while the game is still in Downloads. It should ask you to move it to Applications. Do that and go on.
4. Turn some rows on the page "Sound" in the settings down, play a round and give up, so that the game has something to remember.
5. Press the row. The bar runs, the window closes, and the new version opens by itself. The title page still knows your last round, and the rows are still where they were.
6. After half a minute on the title page nothing in the folder of the game begins with `.snowfear-update`. On a Mac, Shift+Command+. shows hidden files.
7. Do it again on another computer and pull out the network in the middle. The game says that the download broke off, and the old one still starts.
8. On Windows, open the game by a double click inside the zip file and press the row. It should ask you to unpack it first.

Nobody has tried two things yet. Windows Defender may hold on to the new program for some seconds. The game tries again for 5 seconds and otherwise stays the old one. A Mac may ask whether Snowfear may change apps (System Settings, Privacy & Security, App Management). If it does, allow it and press the row again.

## How it works

`src/update.rs` holds the name, the address and the key of this game. `kit-update` from [game-kit](https://github.com/Aquitano/game-kit) asks, loads and puts the new one in place, and `.github/offer.sh` writes and signs `latest.json`.

- The file is `{"signed": "...", "signature": "..."}`. The text in `signed` has the version, the number of the build, and address, size and SHA-256 for each system. The signature is Ed25519, and the game checks it before it reads anything else.
- Every address has to be https. The game sends its version and nothing about the player. GitHub sees the internet address of the player, as with any download.
- The zip stays in memory until all of it is there and right. Then it is unpacked beside the game, and the game asks the new one for its version. Only then do the two change places: on a Mac the whole bundle in one step, on Windows by moving the old program aside first. The old one goes away once the new one has shown its title page for 10 seconds.
- It all happens while the page about it is open. ESC stops it.
- Versions that call each other send their number in bytes that older ones read over (`Note::Build` in `kit-link`).
