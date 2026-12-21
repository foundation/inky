#!/bin/bash
# Install the assembled foundation/inky Composer package into an empty project
# and render an email with it, the way a user's server would:
#
#   1. on the command line, with PHP's default ffi.enable=preload
#   2. in a web request with ffi.enable=true
#   3. in a web request with ffi.enable=preload and the package's preload.php
#   4. in a web request with ffi.enable=preload and no preload script, which
#      must fail with a message that says how to fix it
#
# It also checks that the library bundled for this system is the one in use.
#
# On Windows (run it in Git Bash) check 3 is left out, because PHP cannot
# preload there, and the message in check 4 must not suggest preloading.
#
# Usage: bin/test-php-package.sh <package dir> [expected engine version]
#
# Needs php (with the ffi and opcache extensions) and composer. Do not run it
# as root: PHP refuses to preload as root.

set -euo pipefail

if [ $# -lt 1 ]; then
    echo "Usage: bin/test-php-package.sh <package dir> [expected engine version]" >&2
    exit 1
fi

PACKAGE=$(cd "$1" && pwd)
EXPECTED_VERSION=${2:-}

WINDOWS=false
if [ "$(php -r 'echo PHP_OS_FAMILY;')" = "Windows" ]; then
    WINDOWS=true
fi

# PHP on Windows ends its lines with a carriage return in some builds.
MODULES=$(php -m | tr -d '\r')
REQUIRED_EXTENSIONS=("FFI" "Zend OPcache")
if [ "$WINDOWS" = true ]; then
    # OPcache is needed only for preloading.
    REQUIRED_EXTENSIONS=("FFI")
fi
for ext in "${REQUIRED_EXTENSIONS[@]}"; do
    if ! grep -qx "$ext" <<< "$MODULES"; then
        echo "Error: this PHP has no $ext extension." >&2
        exit 1
    fi
done

WORK=$(cd "$(mktemp -d)" && pwd -P)
if [ "$WINDOWS" = true ]; then
    # php.exe and Composer need Windows paths (C:/...), not Git Bash ones.
    PACKAGE=$(cygpath -m "$PACKAGE")
    WORK=$(cygpath -m "$WORK")
fi
SERVER_PID=
cleanup() {
    if [ -n "$SERVER_PID" ]; then
        kill "$SERVER_PID" 2>/dev/null || true
    fi
    rm -rf "$WORK"
}
trap cleanup EXIT

# The test must not pass because of a library outside the package.
unset INKY_LIB_PATH

echo "==> Installing the package with Composer"
cd "$WORK"
cat > composer.json <<JSON
{
    "require": { "foundation/inky": "*" },
    "repositories": [
        { "type": "path", "url": "$PACKAGE", "options": { "symlink": false } }
    ],
    "minimum-stability": "dev"
}
JSON
composer install --no-interaction --no-progress --quiet

cat > check.php <<'PHP'
<?php
// Renders one email and prints "ok <engine version>", or the error.
require __DIR__ . '/vendor/autoload.php';

use Inky\Driver\FfiDriver;
use Inky\Inky;

if (PHP_SAPI !== 'cli') {
    header('Content-Type: text/plain');
}
try {
    $html = Inky::transformInline(
        '<html><head><style>.button{background:red}</style></head><body>'
        . '<container><button href="https://example.com">Go</button></container></body></html>'
    );
    if (!str_contains($html, 'class="button"') || !str_contains($html, 'background')) {
        throw new RuntimeException('unexpected output: ' . $html);
    }
    echo 'ok ', Inky::version(), "\n";
} catch (Throwable $e) {
    if (PHP_SAPI !== 'cli') {
        http_response_code(500);
    }
    echo 'error ', get_class($e), ': ', $e->getMessage(), "\n";
    exit(1);
}
PHP

cat > bundled.php <<'PHP'
<?php
// Prints the path of the library bundled for this system, or fails.
require __DIR__ . '/vendor/autoload.php';

use Inky\Driver\FfiDriver;

$maps = PHP_OS_FAMILY === 'Linux' ? (string) @file_get_contents('/proc/self/maps') : '';
$musl = PHP_OS_FAMILY === 'Linux' && FfiDriver::detectMusl($maps, file_exists('/etc/alpine-release'));
$dir = FfiDriver::platformDirectory(PHP_OS_FAMILY, php_uname('m'), $musl);
if ($dir === null) {
    fwrite(STDERR, 'no library directory for ' . PHP_OS_FAMILY . ' ' . php_uname('m') . "\n");
    exit(1);
}
$path = __DIR__ . "/vendor/foundation/inky/lib/{$dir}/" . FfiDriver::libraryFileName(PHP_OS_FAMILY);
if (!is_file($path)) {
    fwrite(STDERR, "not bundled: {$path}\n");
    exit(1);
}
echo $path, "\n";
PHP

# Kept in files, not passed with php -r: Git Bash on Windows rewrites
# arguments that look like paths.
cat > free-port.php <<'PHP'
<?php
$server = stream_socket_server('tcp://127.0.0.1:0');
echo explode(':', stream_socket_get_name($server, false))[1];
PHP

cat > fetch.php <<'PHP'
<?php
// Prints the body of /check.php from the local web server on port $argv[1].
$context = stream_context_create(['http' => ['ignore_errors' => true, 'timeout' => 5]]);
$body = @file_get_contents("http://127.0.0.1:{$argv[1]}/check.php", false, $context);
if ($body === false) {
    exit(1);
}
echo trim($body);
PHP

FAILED=0
pass() { echo "  ok    $1"; }
fail() { echo "  FAIL  $1"; echo "        $2"; FAILED=$((FAILED + 1)); }

expect_ok() { # name, output
    case "$2" in
        "ok "*)
            if [ -n "$EXPECTED_VERSION" ] && [ "$2" != "ok $EXPECTED_VERSION" ]; then
                fail "$1" "engine version: got '${2#ok }', expected '$EXPECTED_VERSION'"
            else
                pass "$1 (engine ${2#ok })"
            fi
            ;;
        *) fail "$1" "$2" ;;
    esac
}

echo "==> Checking the bundled library"
if BUNDLED=$(php bundled.php 2>&1 | tr -d '\r'); then
    pass "library for this system is in the package: ${BUNDLED#"$WORK"/vendor/foundation/inky/}"
else
    fail "library for this system is in the package" "$BUNDLED"
fi

echo "==> Command line"
OUT=$(php -d ffi.enable=preload check.php 2>&1 | tr -d '\r' || true)
expect_ok "command line, ffi.enable=preload" "$OUT"

# Ask the built-in web server for check.php. Arguments: extra php options.
web_request() {
    local port out
    port=$(php free-port.php)
    php "$@" -S "127.0.0.1:$port" -t "$WORK" > "$WORK/server.log" 2>&1 &
    SERVER_PID=$!
    out=
    for _ in $(seq 1 50); do
        if out=$(php fetch.php "$port"); then
            break
        fi
        sleep 0.1
    done
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
    SERVER_PID=
    if [ -z "$out" ]; then
        out="no response from the web server: $(head -5 "$WORK/server.log" | tr '\n' ' ')"
    fi
    echo "$out"
}

echo "==> Web requests"
OUT=$(web_request -d ffi.enable=true)
expect_ok "web request, ffi.enable=true" "$OUT"

if [ "$WINDOWS" = true ]; then
    echo "  skip  web request, ffi.enable=preload with preload.php (PHP cannot preload on Windows)"

    OUT=$(web_request -d ffi.enable=preload)
    case "$OUT" in
        error*"preload.php"*) fail "web request, ffi.enable=preload: clear error" "suggests preloading: $OUT" ;;
        error*"ffi.enable=true"*) pass "web request, ffi.enable=preload: clear error" ;;
        *) fail "web request, ffi.enable=preload: clear error" "$OUT" ;;
    esac
else
    OUT=$(web_request -d ffi.enable=preload -d opcache.enable=1 \
        -d "opcache.preload=$WORK/vendor/foundation/inky/preload.php")
    expect_ok "web request, ffi.enable=preload with preload.php" "$OUT"
    if grep -qi "warning\|fatal" "$WORK/server.log"; then
        fail "preload.php starts without warnings" "$(grep -i "warning\|fatal" "$WORK/server.log" | head -3)"
    else
        pass "preload.php starts without warnings"
    fi

    OUT=$(web_request -d ffi.enable=preload -d opcache.enable=1)
    case "$OUT" in
        error*"ffi.enable=true"*"preload.php"*) pass "web request, ffi.enable=preload without preload.php: clear error" ;;
        *) fail "web request, ffi.enable=preload without preload.php: clear error" "$OUT" ;;
    esac
fi

echo
if [ "$FAILED" -gt 0 ]; then
    echo "$FAILED check(s) failed."
    exit 1
fi
echo "All checks passed."
