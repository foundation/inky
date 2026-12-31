# Inky for PHP

Transform [Inky](https://github.com/foundation/inky) email templates into email-safe HTML from PHP. The package calls the Inky engine, a native library that ships inside it, through PHP's FFI extension.

```bash
composer require "foundation/inky:^2.0@beta"
```

Inky 2 is in beta. Composer installs only stable versions unless you name the beta, so the command needs `@beta` until 2.0 is final.

```php
use Inky\Inky;

$html = Inky::transform('<button href="https://example.com">Click</button>');
```

## Requirements

- PHP 8.1 or newer with the FFI extension
- One of the systems below. The native library for each is in the package, so there is nothing else to install.

| System | CPU |
|--------|-----|
| macOS | Apple silicon, Intel |
| Linux with glibc 2.17 or newer (Debian, Ubuntu, RHEL, AlmaLinux, Amazon Linux) | x86-64, ARM64 |
| Linux with musl (Alpine) | x86-64, ARM64 |
| Windows | x86-64 |

On any other system, build `libinky` from the [Inky repository](https://github.com/foundation/inky) with `cargo build -p inky-ffi --release` and set the `INKY_LIB_PATH` environment variable to the file.

## Enable FFI

On the command line (scripts, cron jobs, queue workers), FFI works with PHP's default settings.

For web requests, choose one of these in `php.ini`, then restart PHP:

**Allow FFI everywhere.** The simplest setup. It lets all PHP code on the server call native libraries.

```ini
ffi.enable = true
```

**Keep PHP's default and preload Inky.** PHP then allows FFI calls only from code loaded when the server starts.

```ini
ffi.enable = preload
opcache.enable = 1
opcache.preload = /path/to/vendor/foundation/inky/preload.php
opcache.preload_user = www-data
```

PHP accepts one preload script: if your application has its own, `require` Inky's `preload.php` from it. Restart PHP after each package update. PHP does not support preloading on Windows, so use `ffi.enable = true` there.

If FFI is not usable, Inky throws a `RuntimeException` that says which setting to change. To check first:

```php
use Inky\Driver\FfiDriver;

if (!FfiDriver::isAvailable()) {
    echo FfiDriver::whyUnavailable();
}
```

## API

```php
use Inky\Inky;

Inky::transform($html);                      // components to table markup
Inky::transform($html, columns: 16);         // custom grid
Inky::transformInline($html);                // transform, then inline CSS from <style>
Inky::transformWithData($html, ['name' => 'Ada']); // merge data, transform, inline
Inky::transformHybrid($html);                // fluid divs with ghost tables for Outlook
Inky::toPlainText($html);                    // text part for a multipart email
Inky::build($html, $basePath, $options);     // the full pipeline, same as `inky build`
Inky::validate($html);                       // diagnostics before you send
Inky::validate($html, ['fragment' => true]); // ...for a part of an email
Inky::components();                          // every tag with its attributes and an example
Inky::rules();                               // every validation rule with its fix
Inky::migrate($html);                        // v1 syntax to v2
Inky::version();                             // engine version
```

`Inky::build()` resolves layouts, includes and custom components, merges data, adds the framework CSS, inlines it, and can return a plain-text version. It returns a `BuildResult` (`html`, `text`, `warnings`, `components`) and throws `BuildException` on failure.

To build a part of an email that your own layout wraps, ask for a fragment with the component styles only, and pass your theme as plain values:

```php
$result = Inky::build($html, null, [
    'fragment' => true,                  // no <html>, <head> or <body>
    'framework_css' => 'components',     // grid and components, no page or typography rules
    'variables' => ['primary-color' => '#F97318'],
]);
```

Each diagnostic from `validate()` has a `rule`, a `severity`, a `message`, and where they are known the `line`, `column`, `element` and a `fix`.

If an AI agent writes your templates, point it at `AGENTS.md` in this package.

Full documentation: <https://www.foundationcss.com/inky>

## Development

This repository is a read-only split of [`bindings/php`](https://github.com/foundation/inky/tree/develop/bindings/php) in the Inky repository, plus the native libraries added at release time. Report issues and send pull requests [there](https://github.com/foundation/inky).
