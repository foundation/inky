#!/bin/bash
# Build the WASM module and the editor files for the Node package
# (bindings/node).
# Usage: bin/build-node.sh
#
# wasm-pack writes its own package.json and .gitignore into its output
# directory. bindings/node has a hand-written package.json, so build into
# build/wasm-node and copy only the generated module across.
#
# Requires: wasm-pack (cargo install wasm-pack)

set -euo pipefail
cd "$(dirname "$0")/.."

export PATH="$HOME/.cargo/bin:$PATH"

OUT=build/wasm-node

wasm-pack build crates/inky-wasm --target nodejs --out-dir "../../$OUT"

for file in inky.js inky.d.ts inky_bg.wasm; do
  cp -f "$OUT/$file" "bindings/node/$file"
done

# The two files that give an editor completion for the tags of Inky. They
# hold the version, so they are written at each build and not kept in git.
cargo run --quiet -p inky-cli -- components --format html-data > bindings/node/inky.html-data.json
cargo run --quiet -p inky-cli -- components --format web-types > bindings/node/inky.web-types.json

echo "  -> bindings/node/{inky.js,inky.d.ts,inky_bg.wasm,inky.html-data.json,inky.web-types.json}"
