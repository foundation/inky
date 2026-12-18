#!/bin/bash
# Build the Inky CLI and write the framework CSS to build/inky.css.
# Usage: bin/build.sh [--debug]

cd "$(dirname "$0")/.."

PROFILE="--release"
BIN=target/release/inky
if [ "$1" = "--debug" ]; then
  PROFILE=""
  BIN=target/debug/inky
fi

failed=0

echo "=== Building Rust CLI ==="
if ! cargo build -p inky-cli $PROFILE 2>&1; then
  echo "Rust build failed"
  failed=1
fi

echo ""
# The framework SCSS (crates/inky-core/scss) is embedded in the binary and
# compiled by Inky's own compiler, so ask the binary we just built for the
# CSS. Compiling it with the `sass` CLI gives different output: Dart Sass
# writes computed colors as rgb()/hsl() instead of the hex email clients need.
echo "=== Compiling framework CSS ==="
mkdir -p build
if [ $failed -eq 0 ] &&
  printf '<html><head></head><body></body></html>' |
  "$BIN" build --no-inline-css 2>/dev/null |
    sed -n '/<style type="text\/css">/,/<\/style>/p' |
    sed -e '1d' -e 's|</style>.*||' > build/inky.css &&
  [ -s build/inky.css ]; then
  echo "  -> build/inky.css"
else
  echo "Framework CSS build failed"
  failed=1
fi

if [ $failed -eq 0 ]; then
  echo ""
  echo "=== Build complete ==="
else
  echo ""
  echo "=== Build failed ==="
  exit 1
fi
