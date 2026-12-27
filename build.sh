#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/camera_rig.wasm -o camera-rig/camera-rig.wasm
"$CLI" plugin check camera-rig
"$CLI" plugin test camera-rig --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs camera-rig
rm -f camera-rig.zip
(cd camera-rig && zip -rq ../camera-rig.zip plugin.json camera-rig.wasm icons)
echo "done: camera-rig.zip"
