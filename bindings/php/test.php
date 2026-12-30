<?php

/**
 * Tests for the Inky PHP package.
 * Run: php test.php (after building libinky with `cargo build -p inky-ffi --release`)
 */

declare(strict_types=1);

require_once __DIR__ . '/src/Driver/DriverInterface.php';
require_once __DIR__ . '/src/Driver/FfiDriver.php';
require_once __DIR__ . '/src/BuildResult.php';
require_once __DIR__ . '/src/BuildException.php';
require_once __DIR__ . '/src/Inky.php';

use Inky\Inky;

$passed = 0;
$failed = 0;

function assert_true(string $name, bool $condition, string $detail = ''): void
{
    global $passed, $failed;
    if ($condition) {
        $passed++;
    } else {
        $failed++;
        echo "  FAIL: {$name}\n";
        if ($detail) echo "        {$detail}\n";
    }
}

function assert_equal(string $name, string $actual, string $expected): void
{
    global $passed, $failed;
    if ($actual === $expected) {
        $passed++;
    } else {
        $failed++;
        echo "  FAIL: {$name}\n";
        echo "    expected: {$expected}\n";
        echo "    got:      {$actual}\n";
    }
}

// --- transform ---

echo "transform:\n";

$result = Inky::transform('<button href="#">Click</button>');
assert_true('button produces table', str_contains($result, 'class="button"'));
assert_true('button has href', str_contains($result, 'href="#"'));
assert_true('button has role=presentation', str_contains($result, 'role="presentation"'));

$result = Inky::transform('<container><row><column>Content</column></row></container>');
assert_true('full layout transforms', str_contains($result, 'class="container"'));
assert_true('row transforms', str_contains($result, 'class="row"'));
assert_true('column transforms', str_contains($result, 'columns'));

$result = Inky::transform('<button href="#" size="small" color="alert">Click</button>');
assert_true('v2 size attribute becomes class', str_contains($result, 'small'));
assert_true('v2 color attribute becomes class', str_contains($result, 'alert'));

$result = Inky::transform('<spacer height="20"></spacer>');
assert_true('spacer with v2 height', str_contains($result, 'height="20"'));

$result = Inky::transform('<divider></divider>');
assert_true('divider transforms', str_contains($result, 'class="divider"'));

$result = Inky::transform('<image src="hero.jpg" alt="Hero" width="600">');
assert_true('image transforms to img', str_contains($result, '<img'));
assert_true('image has width', str_contains($result, 'width="600"'));

$result = Inky::transform('<outlook><p>MSO only</p></outlook>');
assert_true('outlook conditional', str_contains($result, '<!--[if mso]>'));

$result = Inky::transform('<not-outlook><p>Modern</p></not-outlook>');
assert_true('not-outlook conditional', str_contains($result, '<!--[if !mso]><!-->'));

// --- transform with columns ---

echo "transform with columns:\n";

$result = Inky::transform('<column>Content</column>', 16);
assert_true('custom column count', str_contains($result, 'small-16') || str_contains($result, 'large-16'));

// --- transformInline ---

echo "transformInline:\n";

$result = Inky::transformInline('<html><head><style>.button { background: red; }</style></head><body><button href="#">Click</button></body></html>');
assert_true('inlines CSS', str_contains($result, 'background'));
assert_true('transforms components', str_contains($result, 'role="presentation"'));

// --- transformWithData ---

echo "transformWithData:\n";

$result = Inky::transformWithData(
    '<button href="{{ url }}">{{ text }}</button>',
    ['url' => 'https://example.com/offer', 'text' => 'See the offer']
);
assert_true('merges data from an array', str_contains($result, 'https://example.com/offer') && str_contains($result, 'See the offer'));
assert_true('transforms components after the merge', str_contains($result, 'class="button"'));

$result = Inky::transformWithData('<p>Hi {{ name }}</p>', '{"name":"Joe"}');
assert_true('accepts data as a JSON string', str_contains($result, 'Hi Joe'));

$result = Inky::transformWithData('<p>Hi there</p>', []);
assert_true('accepts empty data', str_contains($result, 'Hi there'));

// An email with its blanks not filled in must not come back as if it were finished.
$message = null;
try {
    Inky::transformWithData('<p>Hi {{ name }}</p>', '{not json');
} catch (\RuntimeException $e) {
    $message = $e->getMessage();
}
assert_true('data that is not JSON throws', $message !== null);
assert_true('the error says the data is not JSON', $message !== null && str_starts_with($message, 'Invalid data JSON:'), (string) $message);

$message = null;
try {
    Inky::transformWithData('<p>{% if %}</p>', []);
} catch (\RuntimeException $e) {
    $message = $e->getMessage();
}
assert_true('a template that does not parse throws', $message !== null);
assert_true('the error says what is wrong with the template', $message !== null && str_starts_with($message, 'Template parse error:'), (string) $message);

// --- transformHybrid ---

echo "transformHybrid:\n";

$result = Inky::transformHybrid('<container><row><column>Content</column></row></container>');
assert_true('hybrid output has MSO ghost tables', str_contains($result, '<!--[if mso]>'));
assert_true('hybrid output keeps the content', str_contains($result, 'Content'));

// --- toPlainText ---

echo "toPlainText:\n";

$result = Inky::toPlainText('<p>Hello <a href="https://example.com">there</a></p><p>Second line</p>');
assert_true('plain text keeps the words', str_contains($result, 'Hello') && str_contains($result, 'Second line'));
assert_true('plain text has no tags', !str_contains($result, '<p>') && !str_contains($result, '<a '));
assert_true('plain text keeps the link target', str_contains($result, 'https://example.com'));

// --- migrate ---

echo "migrate:\n";

$result = Inky::migrate('<columns large="6" small="12">Content</columns>');
assert_equal('columns to column', $result, '<column lg="6" sm="12">Content</column>');

$result = Inky::migrate('<h-line></h-line>');
assert_equal('h-line to divider', $result, '<divider></divider>');

$result = Inky::migrate('<spacer size="16"></spacer>');
assert_equal('spacer size to height', $result, '<spacer height="16"></spacer>');

// --- migrateWithDetails ---

echo "migrateWithDetails:\n";

$result = Inky::migrateWithDetails('<columns large="6">Content</columns>');
assert_true('returns array', is_array($result));
assert_true('has html field', isset($result['html']));
assert_true('has changes array', isset($result['changes']) && is_array($result['changes']));
assert_true('reports changes', count($result['changes']) > 0);
assert_true('html is migrated', str_contains($result['html'], '<column'));

// --- validate ---

echo "validate:\n";

$result = Inky::validate('<button>No href</button>');
assert_true('returns array', is_array($result));
$rules = array_column($result, 'rule');
assert_true('finds button href issue', in_array('button-no-href', $rules));

$result = Inky::validate('<img src="test.jpg">');
$rules = array_column($result, 'rule');
assert_true('finds missing alt', in_array('missing-alt', $rules));

$result = Inky::validate('<container><button href="#">OK</button></container>');
$errors = array_filter($result, fn($d) => $d['severity'] === 'error');
assert_true('valid template has no errors', count($errors) === 0);

$result = Inky::validate("<container>\n<img src=\"test.jpg\" width=\"10\">\n</container>");
$alt = array_values(array_filter($result, fn($d) => $d['rule'] === 'missing-alt'))[0] ?? [];
assert_true('validate gives the line', ($alt['line'] ?? null) === 2, json_encode($alt));
assert_true('validate gives the column', ($alt['column'] ?? null) === 1);
assert_true('validate gives the element', str_starts_with($alt['element'] ?? '', '<img'));
assert_true('validate gives the fix', str_contains($alt['fix'] ?? '', 'alt'));

$html = '<callout><img src="test.jpg" width="10"></callout>';
$rules = array_column(Inky::validate($html), 'rule');
assert_true('a whole email needs a container', in_array('missing-container', $rules));
$rules = array_column(Inky::validate($html, ['fragment' => true, 'disable' => ['missing-alt']]), 'rule');
assert_true('fragment skips the whole-email rules', !in_array('missing-container', $rules));
assert_true('disable turns a rule off', !in_array('missing-alt', $rules));
assert_true('validate with empty options', is_array(Inky::validate($html, [])));

try {
    Inky::validate('<p>x</p>', ['disable' => ['nope']]);
    assert_true('an unknown rule is an error', false);
} catch (\InvalidArgumentException $e) {
    assert_true('an unknown rule is an error', str_contains($e->getMessage(), 'nope'));
}

$result = Inky::validate('<calout>Hi</calout>', ['fragment' => true]);
$unknown = array_values(array_filter($result, fn($d) => $d['rule'] === 'unknown-tag'))[0] ?? [];
assert_true('finds a misspelled tag', ($unknown['fix'] ?? '') === 'Did you mean <callout>?');

// --- components and rules ---

echo "components:\n";

$list = Inky::components();
$byTag = array_column($list, null, 'tag');
assert_true('lists the components', count($list) > 20);
assert_true('marks a tag that is also HTML', $byTag['button']['html_element'] === true);
assert_true('lists attributes', in_array('href', array_column($byTag['button']['attributes'], 'name')));
assert_true('has an example', str_contains($byTag['button']['example'], '<button'));
assert_true('lists other names', in_array('preview', $byTag['preheader']['aliases']));

$byId = array_column(Inky::rules(), null, 'id');
assert_true('lists the rules', ($byId['missing-alt']['severity'] ?? '') === 'warning' && $byId['missing-alt']['fix'] !== '');

$byName = array_column(Inky::variables(), null, 'name');
assert_true('lists the variables', ($byName['primary-color']['default'] ?? '') === '#1a73b5' && $byName['primary-color']['group'] === 'Global');
assert_true('says what a dark variable colors', ($byName['dark-font-color']['description'] ?? '') === 'The color of text.');

$badge = '<p>Hello <badge color="#136933">ok</badge></p>';
$options = ['fragment' => true, 'framework_css' => 'components'];
$together = Inky::build($badge, null, $options);
assert_true('a build has no css unless asked', $together->css === null && str_contains($together->html, '<style'));
$apart = Inky::build($badge, null, $options + ['separate_css' => true]);
assert_true('separate_css gives the CSS apart from the HTML', !str_contains($apart->html, '<style') && str_contains((string) $apart->css, '@media'));
$trimmed = Inky::build($badge, null, $options + ['separate_css' => true, 'trim_css' => true]);
assert_true('trim_css leaves out the unused rules', $trimmed->css === '' && $trimmed->html === $apart->html);
$typo = Inky::build($badge, null, $options + ['framwork_css' => 'none', 'dark_mode' => false]);
assert_true('an unknown build option is a warning', in_array("Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored.", $typo->warnings, true) && count($typo->warnings) === 2);
$own = Inky::build('<callout>Note</callout><table class="details"><tr><td>Total</td></tr></table>', null, $options);
assert_true("the author's own table gets no component styles", str_contains($own->html, '<table class="details">'));
$found = array_column(Inky::validate('<badge color="success">ok</badge>', ['fragment' => true]), 'rule');
assert_true('a color that is not a color is reported', in_array('invalid-color', $found, true));

$result = Inky::migrateWithDetails('<columns><blockquote>Q</blockquote></columns>');
assert_true('migrate notes a taken-over tag', count($result['notes']) === 1 && str_contains($result['notes'][0], '<blockquote>'));

// --- version ---

echo "version:\n";

$v = Inky::version();
assert_true('returns a string', is_string($v));
assert_true('looks like semver', (bool) preg_match('/^\d+\.\d+\.\d+/', $v));
assert_true('is 2.x', str_starts_with($v, '2.'));

// --- build (full pipeline) ---

echo "build:\n";

$result = Inky::build('<button href="https://x.dev">Go</button>', null, [
    'framework_css' => false,
    'inline_css' => false,
]);
assert_true('build basic: html has button class', str_contains($result->html, 'class="button"'));
assert_true('build basic: warnings empty', $result->warnings === []);
assert_true('build basic: text is null', $result->text === null);
echo "build basic ok\n";

$result = Inky::build('<p>Hi {{ name }}</p>', null, [
    'framework_css' => false,
    'inline_css' => false,
    'plain_text' => true,
    'data' => ['name' => 'Joe'],
]);
assert_true('build data+text: html merged', str_contains($result->html, 'Hi Joe'));
assert_true('build data+text: text merged', str_contains((string) $result->text, 'Hi Joe'));
echo "build data+text ok\n";

$tmp = sys_get_temp_dir() . '/inky-php-build-' . getmypid();
@mkdir($tmp, 0755, true);
file_put_contents("$tmp/layout.html", "<html><body><yield /></body></html>");
$result = Inky::build('<layout src="layout.html"><p>inner</p></layout>', $tmp, [
    'framework_css' => false,
    'inline_css' => false,
]);
assert_true('build layout: inner content present', str_contains($result->html, '<p>inner</p>'));
assert_true('build layout: layout body present', str_contains($result->html, '<body>'));
echo "build layout ok\n";

try {
    Inky::build('<layout src="nope.html"><p>x</p></layout>', $tmp, ['framework_css' => false]);
    echo "FAIL: expected BuildException\n";
    exit(1);
} catch (\Inky\BuildException $e) {
    assert_true('build error: message', str_starts_with($e->getMessage(), "Failed to load layout 'nope.html'"));
    assert_true('build error: warnings is array', is_array($e->warnings));
    echo "build error ok\n";
}

$result = Inky::build('<p>x</p>', null, [
    'framework_css' => false,
    'inline_css' => false,
    'data' => [],
]);
assert_true('build: empty-array data serializes as object', str_contains($result->html, '<p>x</p>'));

$result = Inky::build('<callout>A</callout><callout>B</callout><blockquote>Q</blockquote>', null, [
    'framework_css' => false,
    'inline_css' => false,
]);
assert_true('build: counts the components used', $result->components[0] == ['tag' => 'callout', 'count' => 2, 'html_element' => false], json_encode($result->components));
assert_true('build: marks a taken-over HTML tag', $result->components[1]['tag'] === 'blockquote' && $result->components[1]['html_element'] === true);

$result = Inky::build('<p>Hi</p><button href="https://x.dev">Go</button>', null, [
    'framework_css' => 'components',
    'fragment' => true,
    'variables' => ['primary-color' => '#F97318'],
]);
assert_true('build fragment: no page around it', !str_contains($result->html, '<html') && !str_contains($result->html, '<body'));
assert_true('build fragment: plain HTML stays as written', str_starts_with($result->html, '<p>Hi</p>'), substr($result->html, 0, 80));
assert_true('build fragment: theme variable is used', str_contains(strtolower($result->html), 'background:#f97318'));

$result = Inky::build('<p>x</p>', null, ['variables' => [], 'fragment' => true, 'framework_css' => 'components']);
assert_true('build: an empty list of variables is fine', str_contains($result->html, '<p'));

try {
    Inky::build('<p>x</p>', null, ['variables' => ['primary-color' => "red; @import 'x'"]]);
    assert_true('build: a variable that is not a plain value is refused', false);
} catch (\Inky\BuildException $e) {
    assert_true('build: a variable that is not a plain value is refused', str_contains($e->getMessage(), 'primary-color'));
}

// --- bundled library lookup ---

echo "bundled library lookup:\n";

use Inky\Driver\FfiDriver;

$platforms = [
    // [os family, machine, musl, expected directory]
    ['Darwin', 'arm64', false, 'darwin-arm64'],
    ['Darwin', 'x86_64', false, 'darwin-x64'],
    ['Linux', 'x86_64', false, 'linux-x64'],
    ['Linux', 'aarch64', false, 'linux-arm64'],
    ['Linux', 'x86_64', true, 'linux-x64-musl'],
    ['Linux', 'aarch64', true, 'linux-arm64-musl'],
    ['Linux', 'amd64', false, 'linux-x64'],
    ['Darwin', 'arm64', true, 'darwin-arm64'],
    ['Windows', 'AMD64', false, 'windows-x64'],
    ['Windows', 'x86_64', false, 'windows-x64'],
];
foreach ($platforms as [$os, $machine, $musl, $expected]) {
    assert_equal(
        "platform directory for {$os} {$machine}" . ($musl ? ' musl' : ''),
        (string) FfiDriver::platformDirectory($os, $machine, $musl),
        $expected
    );
}
assert_true('no platform directory for FreeBSD', FfiDriver::platformDirectory('BSD', 'amd64', false) === null);
assert_true('no platform directory for Windows on ARM', FfiDriver::platformDirectory('Windows', 'ARM64', false) === null);
assert_true('no platform directory for 32-bit Windows', FfiDriver::platformDirectory('Windows', 'i586', false) === null);
assert_true('no platform directory for 32-bit ARM', FfiDriver::platformDirectory('Linux', 'armv7l', false) === null);

assert_equal('library file name on macOS', FfiDriver::libraryFileName('Darwin'), 'libinky.dylib');
assert_equal('library file name on Linux', FfiDriver::libraryFileName('Linux'), 'libinky.so');
assert_equal('library file name on Windows', FfiDriver::libraryFileName('Windows'), 'inky.dll');

$muslMaps = "7f1c2a000000-7f1c2a014000 r--p 00000000 fe:01 1234 /lib/ld-musl-x86_64.so.1\n";
$glibcMaps = "7f1c2a000000-7f1c2a028000 r--p 00000000 fe:01 1234 /usr/lib/x86_64-linux-gnu/libc.so.6\n";
assert_true('musl is detected from the process maps', FfiDriver::detectMusl($muslMaps, false) === true);
assert_true('glibc is detected from the process maps', FfiDriver::detectMusl($glibcMaps, false) === false);
assert_true('the process maps win over the Alpine marker', FfiDriver::detectMusl($glibcMaps, true) === false);
assert_true('without process maps, the Alpine marker means musl', FfiDriver::detectMusl('', true) === true);
assert_true('without process maps or marker, glibc is assumed', FfiDriver::detectMusl('', false) === false);

$message = FfiDriver::missingLibraryMessage(null, 'BSD', 'amd64');
assert_true('unsupported platform: message names the system', str_contains($message, 'BSD amd64'));
assert_true('unsupported platform: message names INKY_LIB_PATH', str_contains($message, 'INKY_LIB_PATH'));
$message = FfiDriver::missingLibraryMessage('linux-x64', 'Linux', 'x86_64');
assert_true('missing bundled file: message names the directory', str_contains($message, 'lib/linux-x64'));
assert_true('missing bundled file: message names INKY_LIB_PATH', str_contains($message, 'INKY_LIB_PATH'));
$message = FfiDriver::missingLibraryMessage('windows-x64', 'Windows', 'AMD64');
assert_true('missing bundled file on Windows: message names the DLL', str_contains($message, 'lib/windows-x64/inky.dll'));

putenv('INKY_LIB_PATH=/nonexistent/libinky-test.so');
try {
    new FfiDriver();
    assert_true('INKY_LIB_PATH to a missing file throws', false);
} catch (RuntimeException $e) {
    assert_true(
        'INKY_LIB_PATH to a missing file: message names the variable and the path',
        str_contains($e->getMessage(), 'INKY_LIB_PATH') && str_contains($e->getMessage(), '/nonexistent/libinky-test.so'),
        $e->getMessage()
    );
}
putenv('INKY_LIB_PATH');

// --- FFI availability ---

echo "FFI availability:\n";

$reason = FfiDriver::unavailableReason(false, '1', 'cli', false);
assert_true('no FFI extension: reason names the extension', $reason !== null && str_contains($reason, 'FFI extension'));
assert_true('ffi.enable=true on a web request is usable', FfiDriver::unavailableReason(true, '1', 'fpm-fcgi', false) === null);
assert_true('ffi.enable=preload on the command line is usable', FfiDriver::unavailableReason(true, 'preload', 'cli', false) === null);
assert_true('ffi.enable=preload with the preload script is usable', FfiDriver::unavailableReason(true, 'preload', 'fpm-fcgi', true) === null);
$reason = FfiDriver::unavailableReason(true, 'preload', 'fpm-fcgi', false);
assert_true(
    'ffi.enable=preload on a web request without the preload script: reason gives both fixes',
    $reason !== null && str_contains($reason, 'ffi.enable=true') && str_contains($reason, 'preload.php'),
    (string) $reason
);
foreach (['', '0'] as $off) {
    $reason = FfiDriver::unavailableReason(true, $off, 'cli', false);
    assert_true("ffi.enable='{$off}': reason names the setting", $reason !== null && str_contains($reason, 'ffi.enable'));
}

// PHP cannot preload on Windows, so the advice there is ffi.enable=true only.
$reason = (string) FfiDriver::unavailableReason(true, 'preload', 'cgi-fcgi', false, 'Windows');
assert_true('Windows, ffi.enable=preload on a web request: says ffi.enable=true', str_contains($reason, 'ffi.enable=true'));
assert_true('Windows, ffi.enable=preload on a web request: no preload advice', !str_contains($reason, 'preload.php'));
assert_true('Windows, ffi.enable=preload on a web request: says why', str_contains($reason, 'Windows'));
$reason = (string) FfiDriver::unavailableReason(true, '0', 'cgi-fcgi', false, 'Windows');
assert_true('Windows, ffi.enable off: says ffi.enable=true', str_contains($reason, 'ffi.enable=true'));
assert_true('Windows, ffi.enable off: no preload advice', !str_contains($reason, 'preload.php'));
assert_true('Windows, ffi.enable=preload on the command line is usable', FfiDriver::unavailableReason(true, 'preload', 'cli', false, 'Windows') === null);
$reason = (string) FfiDriver::unavailableReason(true, 'preload', 'fpm-fcgi', false, 'Linux');
assert_true('Linux, ffi.enable=preload on a web request: preload advice stays', str_contains($reason, 'preload.php'));

// --- Summary ---

echo "\n";
if ($failed === 0) {
    echo "All {$passed} tests passed.\n";
} else {
    echo "{$passed} passed, {$failed} failed.\n";
    exit(1);
}
