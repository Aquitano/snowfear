#!/usr/bin/env bash
# A quick browser build to look at things: target/fast.html. The first one takes 6 to 12 minutes, each
# further one half a minute. It has the page for trying things out in it. The one to hand out is built with `mise run web`, which takes 5 minutes.
set -e
cd "$(git rev-parse --show-toplevel)"
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=2
cargo build --release --target wasm32-unknown-unknown --target-dir target/fast --features debug
mise exec -- wasm-bindgen --target no-modules --no-typescript --out-dir target/fast/web \
  target/fast/wasm32-unknown-unknown/release/snowfear.wasm
sed -e 's#target/web/snowfear.wasm#target/fast/web/snowfear_bg.wasm#' -e 's#target/web/#target/fast/web/#' \
  web/pack.ts > target/fast/pack.ts
mise run tailcat
mise exec -- bun target/fast/pack.ts target/fast.html
