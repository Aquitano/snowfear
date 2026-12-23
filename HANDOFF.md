# Snowfear solo playtest handoff

Resume from `handoff/solo` in the private `Aquitano/snowfear` repository. The source is together in this branch. There is no need to find the original worktrees or merge the features again. Thomas stopped the builds on the previous host because the CPU was busy. The combined game still needs its first build and a normal playthrough.

## Brief for the next agent

Finish one short, playable solo run through the Gap. Keep the isometric pixel art throughout, including the opening. Use the same build for sound, lighting, the survivor, the passenger and the new controls. Thomas owns multiplayer. Leave his branch and networking work alone.

Start with the native client. Then deliver one offline browser game at `dist/snowfear.html`. Use the host and mise directly. Avoid containers and parallel Bevy builds. Use `q` for builds and tests on Thomas's Mac or devbox. On another host with no queue, use the commands below.

```sh
git clone --branch handoff/solo git@github.com:Aquitano/snowfear.git
cd snowfear
git switch -c finish/solo
mise trust
mise install
mise exec -- cargo check --locked
mise run check
mise exec -- cargo run --locked
```

In an existing checkout, fetch the branch and start from it with `git fetch origin handoff/solo` and `git switch -c finish/solo FETCH_HEAD`. Keep local edits safe. Linux needs a C toolchain, a graphical session and the ALSA runtime. The [tool versions and build tasks](mise.toml) include the Rust web target, wasm-bindgen, Binaryen and Bun. Reuse one Cargo target directory. The old HTML previews and compiled binaries are deliberately ignored by Git.

## What survived the move

| Commit | Contents |
| --- | --- |
| `9ef413c` | Last shared main checkpoint. Gear, audio, frost, steadier motion, survivor, chair and clickable HUD. |
| `9dc3369` | In-engine opening, mouse movement and actions, new scenery, first two trips without outdoor enemies. |
| `78181e9` | HUD and scenery fixes. Use this to compare behavior before lighting and Hanne. |
| `a48418d` | Lighting, moving shadows, day and night, windows and lamps. |
| `546b663` | Hanne Voss, including her last platform placement changes. This commit branches from `9dc3369`. |
| `87b2095` | Combined source. The only textual conflict was in [the Bevy schedule](src/main.rs). It keeps the player's light update and the chained stranger and passenger poses. |

The native client at `9ef413c` played audio, muted and resumed, accepted HUD clicks and returned the player to the train without their loot after freezing. An earlier integration test reached the Gap in three trips with walking and journey time skipped. That run lacked the new lighting and passenger. For the combined source, only formatting, locked offline Cargo metadata and Git whitespace checks have passed. No final review, build, performance measurement or unassisted win has been done on this merge.

## First checks after compiling

1. **Check the new lighting against the passenger.** [The lamp system](src/lamps.rs) gathers figures with `Shade` and registers it for the player and hostile strangers. [Hanne](src/guest.rs) has a separate body. Check her shadow on the platform and by the stove. If she needs `Shade`, give it to her without making her an enemy. She must look ordinary outside and remain harmless. Only after she boards and a tunnel passes should her behavior give anything away.
2. **Check mouse and keyboard together.** In [the mouse code](src/mouse.rs), leave the pointer over one object, walk to another with WASD, then press E. Check that the intended nearby object wins. Try a short click, a held search, a door, the belt and switching back to keyboard. Closing a menu must not also trigger the world underneath. A normal attack must not destroy furniture. Try a high-DPI window too.
3. **Watch the train in motion.** Play the skippable 29-second opening and start again with a skip. The camera should follow the engine into the cabin and give control by the frozen door. Check that the route table is marked, the chair faces the desk and warmth stays hidden aboard. The [radio script](docs/opening.md) has timings for future voice recording. This build uses sound and subtitles.
4. **Inspect light and depth while moving.** Walk between the stove and the lamp. The grate should stay lit, solid walls should block light and the cutaway should not behave like a window. Check windows, the side door, a tunnel and a dusk arrival. Watch rocks, power lines and pipe bridges as the train enters Halt 14. Look for flicker, shadows on the wrong side of a wall and scenery drawing over wires. Compare native and web before tuning performance.

## Playtest and delivery

Play a fresh run without debug shortcuts. Try the Weather post, Halt 14 and Cold store, then revisit a locked room. Check the passenger on the second stop, the cold, gear, storage and an anomaly after a tunnel. Verify that an upgrade is useful and that running out of resources or restarting cannot strand the next run. Check whether a new player can choose a first destination and recognize the cost of ignoring an anomaly without reading the guide.

The [spoiler guide](docs/playtest.md) explains the pry bar, key, workshop, plough and endings. Reserve 4 scrap for heating, another 6 for the plough and 6 coal for the crossing, plus fuel for the trips. The ten-hour co-op campaign, more hubs, housing, a scanner and destructive intruders belong to [later design work](docs/design.md).

Run `mise run play` for the native release and `mise run web` for the standalone HTML. Open the actual file offline in a WebGL 2 browser. Check audio after the first input, mute, mouse targeting, shadows, cold, the ending and restart. Report which build was played, what passed, what remains and the commit. Keep compiled files out of Git.

Thomas asked for a fresh Opus review first. Never run Sol inside the Opus thread. Follow the repository's independent review rules in the parent session before presenting the code as finished. Review all solo changes since `569fd45`, including the interim `9ef413c` checkpoint. Fetch current main before publishing and preserve concurrent work. Do not force-push.
