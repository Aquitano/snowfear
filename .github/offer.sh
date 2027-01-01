#!/usr/bin/env bash
# Writes latest.json, which tells the game of every friend that there is a newer version, and signs it.
# usage: UPDATE_KEY="$(cat key.pem)" offer.sh <version> <build> <folder with the zip files> <address of the release>
# The game trusts nothing but this signature: kit-update reads what is written here, and src/update.rs tests it.
set -euo pipefail
version=$1 build=$2 folder=$3 address=$4
key_in_the_game=$(tr -d '[:space:]' < "$(dirname "$0")/../assets/update-key.txt")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
(umask 077 && printf '%s\n' "$UPDATE_KEY" > "$work/key.pem")
hex() { od -An -v -tx1 | tr -d ' \n'; }
unhex() { printf '%b' "$(sed 's/../\\x&/g')"; }

# With another key the friends would never hear of a newer version again.
if [ "$(openssl pkey -in "$work/key.pem" -pubout -outform DER | tail -c 32 | hex)" != "$key_in_the_game" ]; then
  echo "The secret UPDATE_KEY does not belong to assets/update-key.txt" >&2
  exit 1
fi

files='{}'
for system in windows mac; do
  name=Snowfear-$system.zip
  sum=$(sha256sum "$folder/$name" | cut -d ' ' -f 1)
  files=$(jq -c --arg system "$system" --arg address "$address/$name" --arg sha256 "$sum" \
    --argjson size "$(stat -c %s "$folder/$name")" \
    '.[$system] = {address: $address, size: $size, sha256: $sha256}' <<< "$files")
done
jq -nc --arg version "$version" --arg build "$build" --argjson files "$files" \
  '{version: $version, build: $build, files: $files}' | tr -d '\n' > "$work/signed"
openssl pkeyutl -sign -rawin -inkey "$work/key.pem" -in "$work/signed" -out "$work/signature"
# What the game does before it believes any of it, with the key that is in the game.
unhex <<< "302a300506032b6570032100$key_in_the_game" > "$work/public"
jq -n --rawfile signed "$work/signed" --arg signature "$(hex < "$work/signature")" \
  '{signed: $signed, signature: $signature}' > "$folder/latest.json"
jq -j .signed "$folder/latest.json" > "$work/read"
jq -r .signature "$folder/latest.json" | unhex > "$work/signature"
openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey "$work/public" -in "$work/read" -sigfile "$work/signature"
jq -r '.files | to_entries[] | "\(.value.sha256)  Snowfear-\(.key).zip"' "$work/read" | (cd "$folder" && sha256sum --check --strict)
