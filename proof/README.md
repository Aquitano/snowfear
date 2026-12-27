# Snowfear visual proof for PR #30

These captures were made from the real `dist/snowfear-debug.html` game canvas in WebGL 2 software rendering.

## Rendered facility captures

- [Foundry facility](biome-foundry.png) shows the sound-pressure clue and armour counterplay.
- [Sawmill facility](biome-sawmill.png) shows the tree-cover counterplay.
- [Observatory facility](biome-observatory.png) shows the wind warning and open-field counterplay.
- [Breakwater facility](biome-breakwater.png) shows the thin-ice boss counterplay.
- [Flooded station](biome-flooded-station.png) shows the pump-powered dry lane and its boss clue.

Each image is an in-game frame with the facility name, HUD, player, environment and counterplay text visible.

## Route and smoke proof

- [Optional facility layouts](biome-layouts.svg) shows the four hand-drawn facility maps from `src/stops/sidings.rs`, including boss and blueprint-cache positions.
- [Route progression](progression-route.svg) shows ordinary choices, the marked facility branch, blueprint commitment, boss fight and reward locker.
- [Train-yard screenshot](train-yard.png)
- [Debug-tools screenshot](debug-tools.png)
- [Title-to-train-yard recording](debug-title.mp4)
- [Debug-tools recording](debug-tools.mp4)

All files are uploaded by the `visual proof` GitHub Actions job as the `snowfear-visual-proof-pr-*` artifact on every pull request.
