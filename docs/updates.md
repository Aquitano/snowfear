# Updates

## How a release goes

```sh
git tag -a v0.4.1 -m "What is new" && git push origin v0.4.1
```

That is all, as before. GitHub builds both games, compares their worlds, replaces a running program once on a real Windows and once on a real Mac, and makes the release in this repository. Then it signs a short file, `latest.json`, and puts it with both zip files into the public repository `Aquitano/snowfear-releases`.

The game of a friend asks for that file when it starts. If there is something newer, "Update to 0.4.1" stands on top of the title page. A click loads it, and the game starts again as the new version. What it remembers of the last rounds and how loud it is stay.

- Only tags like `v0.4.1` reach the friends. Each number goes up to 255. A tag like `v0.4.1-try` still makes a release in this repository, but nobody is offered it.
- The number has to go up. No game goes back to a lower one.
- A game that you build at home has no version. It never asks and shows no number on the title page.
- If two people with different versions call each other, both read who has to update. The older one gets the row on the title page.

New friends get the game here, without a login:

- https://github.com/Aquitano/snowfear-releases/releases/latest/download/Snowfear-windows.zip
- https://github.com/Aquitano/snowfear-releases/releases/latest/download/Snowfear-mac.zip

The versions that your friends have today cannot update themselves. They need the first one that can from you, by hand, once.

## What you set up once

Until all of this is done, the workflow skips the last step and says so, and no game asks for anything.

**Before you begin:** whoever knows the address can then load the game. The code, your commit messages and your notes stay private: only the two zip files, `latest.json` and one fixed sentence go there. Your account name is part of the address.

Run this on Linux, in this repository. The `openssl` of a Mac may not know this kind of key.

1. The public place. It needs one file in it, or GitHub refuses a release.

   ```sh
   gh repo create Aquitano/snowfear-releases --public --add-readme --description "Snowfear for Windows and Mac"
   ```

2. The key. The private half becomes the secret `UPDATE_KEY`, the public half goes into the game.

   ```sh
   (umask 077 && openssl genpkey -algorithm ed25519 -out ~/snowfear-update-key.pem)
   gh secret set UPDATE_KEY --repo Aquitano/snowfear < ~/snowfear-update-key.pem
   openssl pkey -in ~/snowfear-update-key.pem -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \n' > assets/update-key.txt
   git add assets/update-key.txt && git commit -m "feat(update): add the public key"
   ```

   Then put `~/snowfear-update-key.pem` into your password manager and delete the file. Whoever has it and can write to the public repository can give your friends any program.

3. The token, which becomes the secret `RELEASES_TOKEN`. Make a fine-grained one at https://github.com/settings/personal-access-tokens/new:
   - Repository access: "Only select repositories", and only `Aquitano/snowfear-releases`
   - Permissions: Contents "Read and write", nothing else. GitHub adds Metadata "Read-only" by itself.

   ```sh
   gh secret set RELEASES_TOKEN --repo Aquitano/snowfear
   ```

   When it runs out, the job `offer` fails and you get a mail. Make a new one, set it, and run the failed job again. That works as long as no newer version is out. If one is, the job stops, because the latest version must never become an older one. Then you need nothing more, since your friends get the newer one.

If you push several tags at once, the jobs `offer` wait for each other. GitHub lets only one of them wait and cancels the others. If that hits the newest version, run its job again.

4. Better, if your plan allows it: keep both secrets where only a tag can use them. Then no workflow on a branch can read them. For a private repository GitHub offers this with Pro, Team and Enterprise, but not with Free. Do this before the first release, because every tag is built with the workflow of its own commit, and an old one without the line below would find no secrets. Use it instead of the two `gh secret set` above, or delete those secrets afterwards.

   ```sh
   R=repos/Aquitano/snowfear/environments/updates
   gh api -X PUT "$R" --input - <<< '{"deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}'
   gh api -X POST "$R/deployment-branch-policies" -f name='v*' -f type=tag
   gh secret set UPDATE_KEY --env updates --repo Aquitano/snowfear < ~/snowfear-update-key.pem
   gh secret set RELEASES_TOKEN --env updates --repo Aquitano/snowfear
   ```

   Then add the line `environment: updates` to the job `offer` in `.github/workflows/desktop.yml`, below `needs: release`. If one of the first two commands fails, your plan does not have it, and you leave the secrets where they are.

## If a release is bad

1. Take it away, so nobody else gets it. Then look which one GitHub calls the latest now. It has to be the one before.

   ```sh
   gh release delete v0.4.1 --repo Aquitano/snowfear-releases --cleanup-tag --yes
   gh release view --repo Aquitano/snowfear-releases --json tagName --jq .tagName
   ```

   If it names another one, say which it is:

   ```sh
   gh release edit v0.4.0 --repo Aquitano/snowfear-releases --latest
   ```

   Do not run the job `offer` of the bad version again. It would publish it once more.

2. Whoever has it already needs a higher number. Either repair it and release `v0.4.2`, or give the last good one a new number. That builds the old code again:

   ```sh
   git tag -a v0.4.2 -m "Back to 0.4.0" "v0.4.0^{}" && git push origin v0.4.2
   ```

   This works back to the first version that can update itself.

A new version that does not start at all is never put in place, because the old one tries it first. If one starts but breaks before its title page has been there for 10 seconds, the old game is still in a folder beside the new one that begins with `.snowfear-update-`. On Windows it is called `old.exe`: delete `Snowfear.exe`, move `old.exe` out of the folder and call it `Snowfear.exe`. On a Mac `Snowfear.app` in the folder is the old one. Your friends can also load the good one by hand from the addresses above.

If the key is lost or stolen: make a new one as in step 2 and release. The games out there only know the old key, so your friends have to load that one version by hand.

## Check it once

Only a real Windows PC and a real Mac can show this. After the setup:

1. Release `v0.4.0` and load both zip files with a browser, as a friend would. Is 0.4.0 on the title page?
2. Release `v0.4.1`. Wait until the job `offer` is green, then close the game and open it again.
3. Is "Update to 0.4.1" there? On the Mac, press it once while the game is still in Downloads: it should ask you to move it to Applications. Move it there with the Finder and go on.
4. Set the sound to low, play a round and give up, so that the game has something to remember. It forgets both when it is closed, as it always has, but not when it updates itself.
5. Press it. Does the bar run, does the window close, and does 0.4.1 open by itself? Does the title page still know your last round, and is the sound still low?
6. Look at the folder of the game: half a minute on the title page later there is nothing beside it that begins with `.snowfear-update` (on a Mac, Shift+Command+. shows hidden files).
7. Start the update once more on another computer and pull out the network in the middle. The game should say that the download broke off, and the old one should still start.
8. On Windows, open the game once by a double click inside the zip file, without unpacking it, and press the row. It should ask you to unpack it first.
9. Let 0.4.0 and 0.4.1 call each other. Does each read who has to update?

Look out for two things that nobody could try here. Windows Defender may hold on to the new program for some seconds. The game tries again for 5 seconds and otherwise stays the old one. A Mac may ask whether Snowfear may change apps (System Settings, Privacy & Security, App Management). If it does, allow it and press the row again.

## How it works

`src/update.rs` holds what the game knows about it, `src/update/fetch.rs` asks and loads, `src/update/place.rs` puts the new one in place, and `.github/offer.sh` writes and signs `latest.json`.

- The file is `{"signed": "...", "signature": "..."}`. The text in `signed` has the version, the number of the build, and address, size and SHA-256 for each system. The signature is Ed25519, and the game checks it before it reads anything else.
- Every address has to be https. The game sends its version and nothing about the player. GitHub sees the internet address of the player, as with any download.
- The zip stays in memory until all of it is there and right. Then it is unpacked beside the game, and the game asks the new one for its version. Only then do the two change places: on a Mac the whole bundle in one step, on Windows by moving the old program aside first. The old one goes away once the new one has shown its title page for 10 seconds.
- It all happens while the page about it is open. ESC stops it.
- Versions that call each other send their number in bytes that older ones read over (`Note::Build` in `src/link/tunnel.rs`).
