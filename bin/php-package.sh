#!/bin/bash
# Assemble the foundation/inky Composer package: bindings/php plus the native
# libinky libraries, one per supported system, under lib/<system>/.
#
# Packagist serves what is in the foundation/inky-php repository, and
# bindings/php holds no binaries, so the release adds them with this script.
#
# Usage: bin/php-package.sh [--allow-missing] <tarball dir> <package dir>
#
#   <tarball dir>  holds libinky-<rust target>.tar.gz, as the release
#                  workflow builds them
#   <package dir>  the package tree to add lib/ to. If it does not exist, it
#                  is created as a copy of bindings/php.
#
# Every library is required unless --allow-missing is given (for local
# testing with only some of them).

set -euo pipefail

ALLOW_MISSING=false
if [ "${1:-}" = "--allow-missing" ]; then
    ALLOW_MISSING=true
    shift
fi

if [ $# -ne 2 ]; then
    echo "Usage: bin/php-package.sh [--allow-missing] <tarball dir> <package dir>" >&2
    exit 1
fi

TARBALLS=$(cd "$1" && pwd)
PACKAGE=$2
ROOT=$(cd "$(dirname "$0")/.." && pwd)

# Rust target : directory under lib/ : library file name.
# Keep in step with FfiDriver::platformDirectory() in bindings/php.
SYSTEMS="
aarch64-apple-darwin:darwin-arm64:libinky.dylib
x86_64-apple-darwin:darwin-x64:libinky.dylib
x86_64-unknown-linux-gnu:linux-x64:libinky.so
aarch64-unknown-linux-gnu:linux-arm64:libinky.so
x86_64-unknown-linux-musl:linux-x64-musl:libinky.so
aarch64-unknown-linux-musl:linux-arm64-musl:libinky.so
x86_64-pc-windows-msvc:windows-x64:inky.dll
"

if [ ! -d "$PACKAGE" ]; then
    mkdir -p "$PACKAGE"
    cp -R "$ROOT/bindings/php/." "$PACKAGE/"
fi
PACKAGE=$(cd "$PACKAGE" && pwd)

rm -rf "$PACKAGE/lib"
MISSING=0
TOTAL=0
for system in $SYSTEMS; do
    target=${system%%:*}
    rest=${system#*:}
    dir=${rest%%:*}
    file=${rest#*:}
    tarball="$TARBALLS/libinky-$target.tar.gz"
    TOTAL=$((TOTAL + 1))

    if [ ! -f "$tarball" ]; then
        echo "  missing: libinky-$target.tar.gz"
        MISSING=$((MISSING + 1))
        continue
    fi

    mkdir -p "$PACKAGE/lib/$dir"
    tar xzf "$tarball" -C "$PACKAGE/lib/$dir" "$file"
    echo "  lib/$dir/$file ($(wc -c < "$PACKAGE/lib/$dir/$file" | tr -d ' ') bytes)"
done

if [ "$MISSING" -gt 0 ] && [ "$ALLOW_MISSING" = false ]; then
    echo "Error: $MISSING of the $TOTAL libraries are missing from $TARBALLS." >&2
    exit 1
fi

echo "==> PHP package assembled in $PACKAGE"
