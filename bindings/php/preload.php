<?php

/**
 * Preload script for Inky, for servers that keep PHP's default
 * ffi.enable=preload.
 *
 * In that mode PHP allows FFI calls only from preloaded code, so this file
 * loads the Inky classes and registers the bundled libinky with PHP when the
 * server starts. In php.ini:
 *
 *     opcache.preload=/path/to/vendor/foundation/inky/preload.php
 *     opcache.preload_user=www-data
 *
 * PHP accepts one preload script. If you already have one, require this file
 * from it. Restart PHP after you update the package.
 *
 * Not needed with ffi.enable=true, or on the command line.
 */

declare(strict_types=1);

require_once __DIR__ . '/src/Driver/DriverInterface.php';
require_once __DIR__ . '/src/Driver/FfiDriver.php';
require_once __DIR__ . '/src/BuildResult.php';
require_once __DIR__ . '/src/BuildException.php';
require_once __DIR__ . '/src/Inky.php';

\Inky\Driver\FfiDriver::preload();
