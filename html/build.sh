#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --target wasm32-unknown-unknown --release -p thwasm
mkdir -p html/dist/mike/sfx html/dist/mike/music
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/thwasm.wasm" html/dist/
cp html/index.html html/game.css html/title.svg html/jungle.svg html/launcher.js html/game.js html/input.js html/audio.js html/shade.js LICENSE html/dist/
cp assets/mike/atlas.png assets/mike/tiles.png assets/mike/maps.bin assets/mike/CREDITS.md assets/mike/LICENSE.md html/dist/mike/
cp assets/mike/sfx/*.wav html/dist/mike/sfx/
cp assets/mike/music/*.wav html/dist/mike/music/
