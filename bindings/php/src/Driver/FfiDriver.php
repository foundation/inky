<?php

declare(strict_types=1);

namespace Inky\Driver;

use FFI;
use RuntimeException;

class FfiDriver implements DriverInterface
{
    /**
     * Name under which preload.php registers libinky with PHP. Used when
     * ffi.enable=preload, where only preloaded code may call FFI.
     */
    public const PRELOAD_SCOPE = 'inky';

    private FFI $ffi;

    /**
     * @param string|null $libPath    Path to libinky. Default: INKY_LIB_PATH,
     *                                then the library bundled with the package.
     * @param string|null $headerPath Path to inky.h. Default: the bundled header.
     */
    public function __construct(?string $libPath = null, ?string $headerPath = null)
    {
        $preloaded = $libPath === null && $headerPath === null ? self::preloadedScope() : null;
        if ($preloaded !== null) {
            $this->ffi = $preloaded;
            return;
        }

        $reason = self::unavailableReason(
            extension_loaded('ffi'),
            (string) ini_get('ffi.enable'),
            PHP_SAPI,
            false
        );
        if ($reason !== null) {
            throw new RuntimeException($reason);
        }

        $headerPath = $headerPath ?? self::findHeader();
        if ($headerPath === null) {
            throw new RuntimeException('Could not find inky.h header file.');
        }
        $libPath = $libPath ?? self::findLibrary();

        $this->ffi = FFI::cdef(file_get_contents($headerPath), $libPath);
    }

    /**
     * Whether Inky can call libinky in this PHP process.
     */
    public static function isAvailable(): bool
    {
        if (!extension_loaded('ffi')) {
            return false;
        }

        return self::unavailableReason(
            true,
            (string) ini_get('ffi.enable'),
            PHP_SAPI,
            self::preloadedScope() !== null
        ) === null;
    }

    /**
     * Why FFI cannot be used in this PHP process, or null when it can.
     */
    public static function whyUnavailable(): ?string
    {
        $loaded = extension_loaded('ffi');

        return self::unavailableReason(
            $loaded,
            (string) ini_get('ffi.enable'),
            PHP_SAPI,
            $loaded && self::preloadedScope() !== null
        );
    }

    /**
     * Register libinky with PHP for ffi.enable=preload. Call it from an
     * opcache.preload script; the package's preload.php does.
     *
     * A failure is reported as a warning and never thrown: an exception in a
     * preload script stops PHP from starting.
     */
    public static function preload(?string $libPath = null): bool
    {
        try {
            $headerPath = self::findHeader();
            if ($headerPath === null) {
                throw new RuntimeException('Could not find inky.h header file.');
            }
            $libPath = $libPath ?? self::findLibrary();

            // FFI::load() reads the scope name and the library path from the
            // header itself, and the path must be absolute.
            $header = '#define FFI_SCOPE "' . self::PRELOAD_SCOPE . "\"\n"
                . '#define FFI_LIB "' . addcslashes($libPath, '"\\') . "\"\n"
                . file_get_contents($headerPath);

            $tmp = tempnam(sys_get_temp_dir(), 'inky');
            if ($tmp === false || file_put_contents($tmp, $header) === false) {
                throw new RuntimeException('Could not write a temporary header file.');
            }
            try {
                $ffi = FFI::load($tmp);
            } finally {
                @unlink($tmp);
            }
            if ($ffi === null) {
                throw new RuntimeException("PHP could not load {$libPath}.");
            }

            return true;
        } catch (\Throwable $e) {
            trigger_error('Inky preload failed: ' . $e->getMessage(), E_USER_WARNING);

            return false;
        }
    }

    /**
     * Pure form of whyUnavailable(), for tests.
     *
     * @internal
     *
     * @param string $ffiEnable The ffi.enable setting as ini_get() returns it
     * @param bool   $preloaded Whether preload.php registered libinky
     * @param string $osFamily  PHP_OS_FAMILY
     */
    public static function unavailableReason(
        bool $extensionLoaded,
        string $ffiEnable,
        string $sapi,
        bool $preloaded,
        string $osFamily = PHP_OS_FAMILY
    ): ?string {
        if (!$extensionLoaded) {
            return 'Inky needs the PHP FFI extension, which is not loaded. '
                . 'Install or enable ext-ffi, then set ffi.enable=true in php.ini.';
        }

        $setting = strtolower(trim($ffiEnable));
        if (in_array($setting, ['1', 'true', 'on', 'yes'], true)) {
            return null;
        }

        if ($setting === 'preload') {
            // PHP allows FFI on the command line, and in preloaded code.
            if ($preloaded || in_array($sapi, ['cli', 'phpdbg'], true)) {
                return null;
            }

            if ($osFamily === 'Windows') {
                return 'Inky cannot use FFI in this request: ffi.enable is "preload" (the PHP default), '
                    . 'which allows FFI only on the command line and in preloaded code, '
                    . 'and PHP does not support preloading on Windows. '
                    . 'Set ffi.enable=true in php.ini, then restart PHP.';
            }

            return 'Inky cannot use FFI in this request: ffi.enable is "preload" (the PHP default), '
                . 'which allows FFI only on the command line and in preloaded code. '
                . 'Either set ffi.enable=true in php.ini, or set opcache.preload to '
                . dirname(__DIR__, 2) . '/preload.php. Restart PHP afterwards.';
        }

        if ($osFamily === 'Windows') {
            return 'Inky needs FFI, and ffi.enable is off. Set ffi.enable=true in php.ini, then restart PHP.';
        }

        return 'Inky needs FFI, and ffi.enable is off. Set ffi.enable=true in php.ini, '
            . 'or keep ffi.enable=preload and set opcache.preload to '
            . dirname(__DIR__, 2) . '/preload.php. Restart PHP afterwards.';
    }

    /**
     * Directory under lib/ that holds libinky for a system, or null when the
     * package ships no library for it.
     *
     * @internal
     *
     * @param string $osFamily PHP_OS_FAMILY
     * @param string $machine  php_uname('m')
     * @param bool   $musl     Whether the C library is musl (Alpine Linux)
     */
    public static function platformDirectory(string $osFamily, string $machine, bool $musl): ?string
    {
        $cpu = match (strtolower($machine)) {
            'arm64', 'aarch64' => 'arm64',
            'x86_64', 'amd64' => 'x64',
            default => null,
        };
        if ($cpu === null) {
            return null;
        }

        return match ($osFamily) {
            'Darwin' => "darwin-{$cpu}",
            'Linux' => "linux-{$cpu}" . ($musl ? '-musl' : ''),
            // 64-bit Intel/AMD only. PHP has no official Windows build for ARM.
            'Windows' => $cpu === 'x64' ? 'windows-x64' : null,
            default => null,
        };
    }

    /**
     * @internal
     */
    public static function libraryFileName(string $osFamily): string
    {
        return match ($osFamily) {
            'Darwin' => 'libinky.dylib',
            'Windows' => 'inky.dll',
            default => 'libinky.so',
        };
    }

    /**
     * Whether a Linux process runs on musl, not glibc. The two need different
     * builds of libinky.
     *
     * @internal
     *
     * @param string $procMaps      Contents of /proc/self/maps, or '' if unreadable
     * @param bool   $alpineRelease Whether /etc/alpine-release exists
     */
    public static function detectMusl(string $procMaps, bool $alpineRelease): bool
    {
        if ($procMaps !== '') {
            // The loaded C library says which one this PHP binary uses.
            return str_contains($procMaps, 'ld-musl-') || str_contains($procMaps, 'libc.musl-');
        }

        return $alpineRelease;
    }

    /**
     * @internal
     */
    public static function missingLibraryMessage(?string $platformDirectory, string $osFamily, string $machine): string
    {
        $override = 'set the INKY_LIB_PATH environment variable to a libinky built for this system '
            . '(cargo build -p inky-ffi --release in the Inky repository).';

        if ($platformDirectory === null) {
            return "Inky ships no native library for {$osFamily} {$machine}. To use it here, " . $override;
        }

        return "The Inky native library for this system is missing: lib/{$platformDirectory}/"
            . self::libraryFileName($osFamily) . ' is not in the package. '
            . 'Releases of foundation/inky on Packagist include it. Reinstall the package, or '
            . $override;
    }

    public function transform(string $html): string
    {
        return $this->callAndFree('inky_transform', $html);
    }

    public function transformWithColumns(string $html, int $columns): string
    {
        return $this->stringResult($this->ffi->inky_transform_with_columns($html, $columns));
    }

    public function transformInline(string $html): string
    {
        return $this->callAndFree('inky_transform_inline', $html);
    }

    public function transformWithData(string $html, string $dataJson): string
    {
        // No result when the data is not JSON or the template cannot be
        // parsed: stringResult() throws with the reason the library gives.
        return $this->stringResult($this->ffi->inky_transform_with_data($html, $dataJson));
    }

    public function transformHybrid(string $html): string
    {
        return $this->callAndFree('inky_transform_hybrid', $html);
    }

    public function toPlainText(string $html): string
    {
        return $this->callAndFree('inky_to_plain_text', $html);
    }

    public function migrate(string $html): string
    {
        return $this->callAndFree('inky_migrate', $html);
    }

    public function migrateWithDetails(string $html): array
    {
        $json = $this->callAndFree('inky_migrate_with_details', $html);
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    public function validate(string $html): array
    {
        $json = $this->callAndFree('inky_validate', $html);
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    public function validateWithOptions(string $html, string $optionsJson): array
    {
        $json = $this->stringResult($this->ffi->inky_validate_with_options($html, $optionsJson));
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    public function components(): array
    {
        $json = $this->stringResult($this->ffi->inky_components());
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    public function rules(): array
    {
        $json = $this->stringResult($this->ffi->inky_rules());
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    public function variables(): array
    {
        $json = $this->stringResult($this->ffi->inky_variables());
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    public function version(): string
    {
        return $this->stringResult($this->ffi->inky_version());
    }

    public function build(string $html, ?string $basePath, string $optionsJson): array
    {
        $json = $this->stringResult($this->ffi->inky_build($html, $basePath, $optionsJson));
        return json_decode($json, true, 512, JSON_THROW_ON_ERROR);
    }

    /**
     * Why the last call gave no result, or null when the library has no reason.
     */
    private function lastError(): ?string
    {
        $ptr = $this->ffi->inky_last_error();
        if ($ptr === null || FFI::isNull($ptr)) {
            return null;
        }
        try {
            return FFI::string($ptr);
        } finally {
            $this->ffi->inky_free($ptr);
        }
    }

    /**
     * Call an FFI function that takes a single string arg and returns a string.
     */
    private function callAndFree(string $fn, string $input): string
    {
        return $this->stringResult($this->ffi->{$fn}($input));
    }

    /**
     * Copy and free a char* result. A null result is a failure: the
     * exception has the reason the library gives.
     *
     * @param mixed $ptr CData pointer returned by libinky
     */
    private function stringResult($ptr): string
    {
        if ($ptr === null || FFI::isNull($ptr)) {
            throw new RuntimeException($this->lastError() ?? 'inky native call failed (null result)');
        }
        try {
            return FFI::string($ptr);
        } finally {
            $this->ffi->inky_free($ptr);
        }
    }

    private static function findHeader(): ?string
    {
        $candidates = [
            __DIR__ . '/../stubs/inky.h',
            __DIR__ . '/../../stubs/inky.h',
        ];
        foreach ($candidates as $path) {
            if (file_exists($path)) {
                return realpath($path);
            }
        }
        return null;
    }

    /**
     * libinky as registered by preload.php, or null when it was not preloaded
     * or this code may not ask.
     */
    private static function preloadedScope(): ?FFI
    {
        if (!extension_loaded('ffi')) {
            return null;
        }
        try {
            return FFI::scope(self::PRELOAD_SCOPE);
        } catch (\FFI\Exception $e) {
            return null;
        }
    }

    private static function isMusl(): bool
    {
        if (PHP_OS_FAMILY !== 'Linux') {
            return false;
        }
        $maps = @file_get_contents('/proc/self/maps');

        return self::detectMusl($maps === false ? '' : $maps, file_exists('/etc/alpine-release'));
    }

    /**
     * @throws RuntimeException when no library can be found
     */
    private static function findLibrary(): string
    {
        $override = getenv('INKY_LIB_PATH');
        if (is_string($override) && $override !== '') {
            if (!is_file($override)) {
                throw new RuntimeException(
                    "INKY_LIB_PATH points to {$override}, which does not exist."
                );
            }

            return $override;
        }

        $name = self::libraryFileName(PHP_OS_FAMILY);
        $platform = self::platformDirectory(PHP_OS_FAMILY, php_uname('m'), self::isMusl());

        $candidates = [];
        if ($platform !== null) {
            // Bundled with the package
            $candidates[] = dirname(__DIR__, 2) . "/lib/{$platform}/{$name}";
        }
        // Development: cargo build output in the Inky repository
        $candidates[] = __DIR__ . "/../../../../target/release/{$name}";
        $candidates[] = __DIR__ . "/../../../../target/debug/{$name}";
        if (PHP_OS_FAMILY !== 'Windows') {
            // System-installed
            $candidates[] = "/usr/local/lib/{$name}";
            $candidates[] = "/usr/lib/{$name}";
        }

        foreach ($candidates as $path) {
            if (is_file($path)) {
                return realpath($path);
            }
        }

        throw new RuntimeException(self::missingLibraryMessage($platform, PHP_OS_FAMILY, php_uname('m')));
    }
}
