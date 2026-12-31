---
raw: true
title: "Language Bindings"
description: "Official Inky bindings for Node.js, PHP, Python, Ruby, and Go. Transform Inky markup to email HTML in any language."
nav_group: "Guides"
nav_order: 2
---

# Language Bindings

Inky provides official bindings for Node.js, PHP, Python, Ruby, and Go. All bindings expose the same core transform/validate/migrate API and the full `build` pipeline in-process (see [Build Pipeline](#build-pipeline) below).

For complete working examples with build scripts and email sending, see:
[Node.js](https://github.com/foundation/inky-example-node) |
[PHP](https://github.com/foundation/inky-example-php) |
[Python](https://github.com/foundation/inky-example-python) |
[Ruby](https://github.com/foundation/inky-example-ruby) |
[Go](https://github.com/foundation/inky-example-go)

## Common API

Every binding provides these functions:

| Function | Description |
|----------|-------------|
| `transform(html, columns?)` | Transform Inky HTML into email-safe table markup |
| `transformInline(html)` | Transform and inline CSS from `<style>` blocks |
| `transformWithData(html, dataJson)` | Transform with JSON data merge, then inline CSS. An error if the data is not valid JSON or the template cannot be rendered |
| `transformHybrid(html)` | Transform using hybrid output (div + MSO ghost tables) |
| `toPlainText(html)` | Convert HTML to plain text for multipart email |
| `migrate(html)` | Migrate v1 syntax to v2 (returns HTML string) |
| `migrateWithDetails(html)` | Migrate v1 syntax, returns `{html, changes[], notes[]}` |
| `validate(html, options?)` | Validate template, returns array of diagnostics |
| `components()` | The component reference: every tag with its attributes and an example |
| `rules()` | The validation rules: what each checks and how to fix it |
| `variables()` | The variables of the stylesheet: what the `variables` option of `build` can set |
| `version()` | Get the Inky engine version |

Every binding also provides `build`, described below.

An AI agent that writes templates should read the [guide for AI agents](agents.md). Each package ships it as `AGENTS.md`.

### Diagnostics

Diagnostics from `validate()` are objects/dicts with these fields:

| Field | Description |
|-------|-------------|
| `severity` | `"warning"` or `"error"` |
| `rule` | The rule id, such as `missing-alt` |
| `message` | What is wrong |
| `line`, `column` | Where the element starts in the template, counted from 1. Left out for a finding about the whole email |
| `element` | The tag as written in the template |
| `fix` | What to change |

There is one diagnostic for each element, so three images without `alt` give three diagnostics.

### Validate options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `disable` | list of strings | none | Rule ids to turn off. An unknown id is an error |
| `fragment` | bool | `false` | The template is a part of an email: the rules for a whole email (`missing-container`, `missing-lang`, `missing-preheader`, `spam-image-heavy`, `spam-missing-unsubscribe`) are skipped |
| `columns` | int | `12` | Number of grid columns |

```php
$diagnostics = Inky::validate($html, ['fragment' => true, 'disable' => ['insecure-link']]);
```

```js
const diagnostics = inky.validate(html, { fragment: true, disable: ["insecure-link"] });
```

```python
diagnostics = inky.validate(html, fragment=True, disable=["insecure-link"])
```

```ruby
diagnostics = Inky.validate(html, fragment: true, disable: ["insecure-link"])
```

An option that is not valid raises `InvalidArgumentException` (PHP), `Error` (Node), `ValueError` (Python) or `ArgumentError` (Ruby).

### Components and rules

`components()` returns one entry for each tag: `tag`, `summary`, `since` (`"v1"`, or `"v2"` for a tag Inky v1 does not have), `aliases` (other names Inky accepts, such as `columns` for `column`), `html_element` (`true` when the tag is also standard HTML, which Inky takes over), `attributes` (each with `name`, `description`, where it has one a `default`, and `values` when it takes one of a few words, such as `["xs", "sm", "md", "lg"]`) and an `example`. A `description` is a sentence or two of text; code in it, such as a class or a value, is between backticks.

`rules()` returns one entry for each validation rule: `id`, `severity`, `stage` (`"source"` or `"output"`), `summary`, `fix` and `whole_email` (`true` for a rule that `fragment` skips).

`variables()` returns one entry for each variable of the stylesheet, in the order of the stylesheet: `name` (without the `$`), `default`, `group` (`"Global"`, `"Button"`, `"Dark mode"`) and, for some, a `description`. A `default` is a value such as `#006bbb`, or an expression that names other variables, such as `$light-gray`. In an attribute entry of `components()`, `value` is `"color"` for an attribute that takes a CSS color.

Use them to show a reference in your own tool, to check a tag name before you write it, or to give an AI agent the facts in place of a guess.

## Build Pipeline

`build` runs the same pipeline as `inky build`: layout resolution, custom `<ink-*>` components, includes, template data merge, framework SCSS compilation and injection, component transform, CSS inlining, and output cleanup. A library consumer calling `build` produces byte-identical output to the CLI.

Every language's `build` takes the same three inputs — `html`, an optional `basePath`, and an options object/map — and the option keys are identical across languages. In Node.js, `basePath` is a key of the options object, next to `files` (see [Node.js](#nodejs)):

| Option | Type | Default | Same as CLI flag |
|--------|------|---------|-------------------|
| `inline_css` | bool | `true` | `--no-inline-css` (inverted) |
| `framework_css` | bool or string | `true` | `true`/`"full"`, `"components"` (`--components-css`), `false`/`"none"` (`--no-framework-css`) |
| `variables` | object/map | none | `--var name=value`: theme variables for the stylesheet, as plain values |
| `fragment` | bool | `false` | `--fragment`: the template is a part of an email, so the result has no `<html>`, `<head>` or `<body>` |
| `components_dir` | string | `"components"` | n/a (config `components`) |
| `columns` | int | `12` | `--columns` |
| `hybrid` | bool | `false` | `--hybrid` |
| `bulletproof_buttons` | bool | `false` | `--bulletproof-buttons` |
| `plain_text` | bool | `false` | `--plain-text` |
| `separate_css` | bool | `false` | `--separate-css`: take the `<style>` blocks out of the HTML and give their CSS in the `css` field of the result |
| `trim_css` | bool | `false` | `--trim-css`: leave out the rules of the stylesheet for classes that the email does not use |
| `data` | object/map | none | `--data` (as parsed JSON, not a file path) |

An option that Inky does not know is not an error. The build goes on, and `warnings` starts with a note for each one: `Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored.`

The result has `html`, `text` (when `plain_text` is on), `css` (when `separate_css` is on), `warnings`, and `components`: the components the template used, in the order they first appear, each with `tag`, `count` and `html_element`. `html_element` is `true` for a standard HTML tag that Inky replaced with its own markup (`<button>`, `<menu>`, `<center>`, `<video>`, `<blockquote>`).

**Building a part of an email.** When another system wraps the result in its own layout, build a fragment with the component styles only:

```php
$result = Inky::build($html, null, [
    'fragment' => true,
    'framework_css' => 'components',
    'variables' => ['primary-color' => '#F97318'],
]);
```

`"components"` keeps the grid and every component, with their responsive and dark mode rules, and leaves out the typography and the rules for bare elements such as `body`, `h1` and `p`. Text that is not an Inky component keeps the look of the email around it. So does a table or an image that the template writes itself: with CSS inlining, the rules for bare `table`, `tr`, `td`, `th` and `img` tags go only to the markup of the components.

The CSS that cannot be inlined (media queries, dark mode) is in a `<style>` block at the end of the fragment. Gmail does not read a `<style>` block in the `<body>`, so use `'separate_css' => true`: the HTML then has no `<style>` block and the CSS is in `$result->css`, for the `<head>` of your own page. `'trim_css' => true` keeps only the rules for the classes that the fragment uses. To leave the dark mode rules out, pass `'variables' => ['dark-mode' => 'false']`. `variables` takes plain values such as a color or a size. Inky refuses a value that could add CSS of its own, so a value from a settings screen is safe to pass. See [Style Reference](styles.md#component-styles-only).

**`basePath` resolution:** `basePath` is a single directory. Every `src`/`href` the pipeline resolves — the layout, includes, custom components, and linked SCSS/CSS files — resolves relative to `basePath`, regardless of which file references it. A partial included from a layout, and a `<link>` inside that partial, both resolve against `basePath`, not against the layout's or partial's own directory. Pass `null`/`nil`/`None`/`""` to disable filesystem resolution entirely (stdin-style input with no layouts/includes/components).

**A template can read any file that the process can read.** A path may leave `basePath`: `<layout src="../layouts/default.html">` is the usual way to reach a layout, and `<include src="/etc/hosts">` is read too. Build only templates that you trust with `basePath`. For a template that comes from a user, give the files from memory: Node's `files` option reads nothing but the entries you pass.

On failure, `build` raises a language-specific typed exception carrying the non-fatal warnings collected before the failure (e.g. an unreadable linked SCSS file) — the same warnings a successful build would report. See each language's section for the exact exception type.

**Node.js builds from a directory or from memory.** The WebAssembly module cannot read files itself, so the Node package gives them to it: from `basePath`, a directory on disk, or from `files`, an object of path to content. The result is the same email, byte for byte, as `inky build` gives. Node also has `componentsUsed(html)` for a template you do not build.

---

## Node.js

**Package:** [`@foundation/inky`](https://www.npmjs.com/package/@foundation/inky) on npm
**Engine:** WASM (compiled from Rust via wasm-bindgen)
**Requires:** Node.js (any recent version)

### Install

```bash
npm install @foundation/inky@beta
```

Inky 2 is in beta. npm keeps the newest beta under the tag `beta`, so `@beta` always installs it. Until 2.0 is final, a plain `npm install @foundation/inky` installs the newest beta too.

The unscoped `inky` package on npm is Inky v1. The 2.0 betas published there, up to `2.0.0-beta.10`, expose a different, lower-level API; use `@foundation/inky`.

### API

```js
const inky = require("@foundation/inky");

// Transform
const html = inky.transform('<button href="#">Click</button>');
const html16 = inky.transform('<row><column>Wide</column></row>', { columns: 16 });

// Transform + inline CSS
const inlined = inky.transformInline(`
  <style>.button { background: blue; }</style>
  <button href="#">Click</button>
`);

// Transform with data merge
const merged = inky.transformWithData(
  '<button href="{{ url }}">{{ text }}</button>',
  JSON.stringify({ url: "https://example.com", text: "Click" })
);

// Migrate v1 to v2
const migrated = inky.migrate('<columns large="6">Content</columns>');

// Migrate with change details
const result = inky.migrateWithDetails('<columns large="6">Content</columns>');
// result.html    => '<column lg="6">Content</column>'
// result.changes => ['<columns> -> <column>', ...]

// Validate
const diagnostics = inky.validate('<button>No href</button>');
// [{ severity: "error", rule: "button-no-href", message: "...", line: 1, column: 1,
//    element: "<button>", fix: "..." }]

const diagnostics16 = inky.validate(html, { columns: 16 });
const partial = inky.validate(html, { fragment: true, disable: ["insecure-link"] });

// The component reference, the rules, and the components a template uses
const components = inky.components();
const rules = inky.rules();
const variables = inky.variables();   // [{ name: "primary-color", default: "#006bbb", group: "Global" }, ...]
const used = inky.componentsUsed('<callout>Hi</callout><blockquote>Q</blockquote>');
// [{ tag: "callout", count: 1, html_element: false },
//  { tag: "blockquote", count: 1, html_element: true }]

// Version
console.log(inky.version()); // "2.0.0"
```

### Build pipeline

`build` takes the template and one options object. The template's files come from a directory:

```js
const fs = require("node:fs");

const source = fs.readFileSync("src/emails/welcome.inky", "utf8");
try {
  const result = inky.build(source, {
    basePath: "src/emails",
    data: { user: { name: "Alice" } },
    plain_text: true,
  });
  console.log(result.html);
  console.log(result.text);       // undefined unless plain_text: true was passed
  console.log(result.warnings);   // string[]
  console.log(result.components); // [{ tag, count, html_element }]
} catch (e) {
  console.error(e.message, e.warnings);
}
```

Or from memory, where there is no disk to read, or the templates live in a database:

```js
const result = inky.build('<layout src="shell.inky"><ink-card title="Hi">Welcome</ink-card>', {
  files: {
    "shell.inky": "<html lang=\"en\"><body><container><yield></container></body></html>",
    "components/card.inky": "<callout><h2>$title$</h2><yield></callout>",
  },
});
```

A key of `files` is the path as the template writes it: `<include src="partials/header.inky">` reads `"partials/header.inky"`, and `<ink-card>` reads `"components/card.inky"`. An include inside `partials/header.inky` is looked up in `partials/`. Give `basePath` or `files`, not both. With neither, a build reads no files.

`build` throws an `Error` when the build fails, for example for a layout that is not there. The error has `warnings`: the notes collected before the failure.

### TypeScript

Type definitions are included. Key types:

```ts
interface TransformOptions { columns?: number; }
interface ValidateOptions { columns?: number; disable?: string[]; fragment?: boolean; }
interface Diagnostic {
  severity: "warning" | "error"; rule: string; message: string;
  line?: number; column?: number; element?: string; fix?: string;
}
interface MigrateResult { html: string; changes: string[]; notes: string[]; }
interface ComponentInfo { tag: string; summary: string; since: "v1" | "v2"; aliases: string[];
  html_element: boolean; attributes: ComponentAttribute[]; example: string; }
interface ComponentUse { tag: string; count: number; html_element: boolean; }
interface BuildOptions { basePath?: string; files?: Record<string, string>;
  data?: Record<string, unknown>; plain_text?: boolean; /* and the other build options */ }
interface BuildResult { html: string; text?: string; warnings: string[]; components: ComponentUse[]; }
interface RuleInfo { id: string; severity: "warning" | "error"; stage: "source" | "output";
  summary: string; fix: string; whole_email: boolean; }
```

### Editor completion

The package has two files that give an editor completion for the tags and attributes of Inky: `inky.html-data.json` for VS Code and `inky.web-types.json` for PhpStorm and WebStorm. The JetBrains editors find theirs through the `package.json` of the package. For VS Code, see [Editor Completion](getting-started.md#editor-completion).

---

## PHP

**Package:** `foundation/inky` on Packagist
**Engine:** Native shared library (`libinky`), called through PHP's FFI extension
**Requires:** PHP >= 8.1 with the FFI extension

### Install

```bash
composer require "foundation/inky:^2.0@beta"
```

Inky 2 is in beta. Composer installs only stable versions unless you name the beta, so the command needs `@beta` until 2.0 is final.

The package includes `libinky` for these systems, so there is nothing else to download or build:

| System | CPU |
|--------|-----|
| macOS | Apple silicon, Intel |
| Linux with glibc 2.17 or newer (Debian, Ubuntu, RHEL, AlmaLinux, Amazon Linux) | x86-64, ARM64 |
| Linux with musl (Alpine) | x86-64, ARM64 |
| Windows | x86-64 |

On any other system, build `libinky` yourself (see [Building the Shared Library](#building-the-shared-library)) and set the `INKY_LIB_PATH` environment variable to the file.

### Enable FFI

FFI ships with PHP, but PHP limits it by default. What you need depends on where Inky runs:

| Where | What to do |
|-------|------------|
| Command line (scripts, cron jobs, queue workers) | Nothing. FFI works with PHP's default settings. |
| Web requests | Choose one of the two options below. |

**Option A: allow FFI everywhere.** One line in `php.ini`:

```ini
ffi.enable = true
```

This is the simplest setup. It lets all PHP code on the server call native libraries, not only Inky.

**Option B: keep PHP's default and preload Inky.** With the default `ffi.enable = preload`, PHP allows FFI calls only from code that is loaded when the server starts. Point PHP at the preload script that comes with the package:

```ini
ffi.enable = preload
opcache.enable = 1
opcache.preload = /path/to/vendor/foundation/inky/preload.php
opcache.preload_user = www-data
```

Things to know about option B:

- PHP accepts one preload script. If your application already has one, `require` Inky's `preload.php` from it.
- Restart PHP after you update the package. Preloaded code stays in memory until then.
- PHP does not support preloading on Windows. Use option A there.

Both settings are system-level: they go in `php.ini` and cannot be changed with `ini_set()` or `.user.ini`. Restart PHP (or PHP-FPM) after you change them.

If FFI is not usable, Inky throws a `RuntimeException` that says which setting to change. To test for it without an exception, call `Inky\Driver\FfiDriver::isAvailable()`, or `FfiDriver::whyUnavailable()` for the reason.

### API

```php
use Inky\Inky;

// Transform
$html = Inky::transform('<button href="#">Click</button>');
$html = Inky::transform('<row><column>Content</column></row>', columns: 16);

// Transform + inline CSS
$html = Inky::transformInline('<style>...</style><button href="#">Click</button>');

// Transform with data merge (an array, or a JSON string)
$html = Inky::transformWithData(
    '<button href="{{ url }}">{{ text }}</button>',
    ['url' => 'https://example.com', 'text' => 'Click']
);

// Hybrid output (fluid divs, with ghost tables for Outlook)
$html = Inky::transformHybrid('<row><column>Content</column></row>');

// Plain text for the text part of a multipart email
$text = Inky::toPlainText($html);

// Migrate
$html = Inky::migrate('<columns large="6">Content</columns>');

// Migrate with details
$result = Inky::migrateWithDetails('<columns large="6">Content</columns>');
// $result['html']    => '<column lg="6">Content</column>'
// $result['changes'] => ['<columns> -> <column>', ...]
// $result['notes']   => things migrate left for you to look at, such as a plain
//                       <blockquote>, which is a component in v2

// Validate
$diagnostics = Inky::validate('<button>No href</button>');
// [['severity' => 'error', 'rule' => 'button-no-href', 'message' => '...',
//   'line' => 1, 'column' => 1, 'element' => '<button>', 'fix' => '...']]

$diagnostics = Inky::validate($html, ['fragment' => true, 'disable' => ['insecure-link']]);

// The component reference and the rules
$components = Inky::components();
$rules = Inky::rules();
$variables = Inky::variables();   // [['name' => 'primary-color', 'default' => '#006bbb', 'group' => 'Global'], ...]

// Version
echo Inky::version(); // "2.0.0"
```

### Build

```php
use Inky\Inky;
use Inky\BuildException;

try {
    $result = Inky::build(
        file_get_contents('src/emails/welcome.inky'),
        'src/emails',                       // basePath — resolves layouts, includes, components, linked SCSS/CSS
        ['data' => ['user' => ['name' => 'Alice']], 'hybrid' => false],
    );
    echo $result->html;
    echo $result->text;      // null unless 'plain_text' => true was passed
    print_r($result->warnings);
    print_r($result->components); // [['tag' => 'button', 'count' => 2, 'html_element' => true], ...]
} catch (BuildException $e) {
    echo $e->getMessage();
    print_r($e->warnings);   // non-fatal notes collected before the failure
}
```

`Inky::build(string $html, ?string $basePath, array $options = []): BuildResult` throws `BuildException` (a `RuntimeException`) on pipeline failure. See [Build Pipeline](#build-pipeline) for the option keys and `basePath` resolution rule.

### Errors

General functions (`transform`, `migrate`, `validate`, …) throw a plain `RuntimeException` if the native call fails. `transformWithData` throws one when the data is not valid JSON or the template has a syntax error, and the message is the reason: `Invalid data JSON: key must be a string at line 1 column 2`. `build` throws `BuildException` instead, which carries `->warnings`.

---

## Python

**Package:** `inky-email` on PyPI
**Engine:** Native shared library via ctypes
**Requires:** Python >= 3.8

### Install

```bash
pip install inky-email
```

Inky 2 is in beta, and every version of the package on PyPI is a beta. pip installs the newest beta when a package has no stable version, so the command needs no `--pre`.

You also need the `libinky` shared library. Build from source:

```bash
cargo build -p inky-ffi --release
```

The library searches these paths automatically:
1. `target/release/` (development)
2. Bundled with the package
3. `/usr/local/lib/`
4. `/usr/lib/`

### API

```python
import inky

# Transform
html = inky.transform('<button href="#">Click</button>')
html = inky.transform('<row><column>Content</column></row>', columns=16)

# Transform + inline CSS
html = inky.transform_inline('<style>...</style><button href="#">Click</button>')

# Transform with data merge
html = inky.transform_with_data(
    '<button href="{{ url }}">{{ text }}</button>',
    '{"url": "https://example.com", "text": "Click"}'
)

# Hybrid output (fluid divs, with ghost tables for Outlook)
html = inky.transform_hybrid('<row><column>Content</column></row>')

# Plain text for a multipart email
text = inky.to_plain_text(html)

# Migrate
html = inky.migrate('<columns large="6">Content</columns>')

# Migrate with details
result = inky.migrate_with_details('<columns large="6">Content</columns>')
# result['html']    => '<column lg="6">Content</column>'
# result['changes'] => ['<columns> -> <column>', ...]

# Validate
diagnostics = inky.validate('<button>No href</button>')
# [{'severity': 'error', 'rule': 'button-no-href', 'message': '...',
#   'line': 1, 'column': 1, 'element': '<button>', 'fix': '...'}]

diagnostics = inky.validate(html, fragment=True, disable=["insecure-link"])

# The component reference and the rules
components = inky.components()
rules = inky.rules()
variables = inky.variables()   # [{"name": "primary-color", "default": "#006bbb", "group": "Global"}, ...]

# Version
print(inky.version())  # "2.0.0"
```

Note: Python uses `snake_case` -- `transform_inline`, `migrate_with_details`.

### Build

```python
import inky
from inky import InkyBuildError

try:
    result = inky.build(
        open("src/emails/welcome.inky").read(),
        base_path="src/emails",   # resolves layouts, includes, components, linked SCSS/CSS
        data={"user": {"name": "Alice"}},
        hybrid=False,
    )
    print(result.html)
    print(result.text)      # None unless plain_text=True was passed
    print(result.warnings)
except InkyBuildError as e:
    print(str(e))
    print(e.warnings)       # non-fatal notes collected before the failure
```

`inky.build(html, base_path=None, **options)` returns a `BuildResult` dataclass (`html`, `text`, `warnings`, `components`) and raises `InkyBuildError` on pipeline failure. See [Build Pipeline](#build-pipeline) for the option keys and `base_path` resolution rule.

### Errors

General functions raise `InkyError` (a `RuntimeError` subclass) if the native call fails. `transform_with_data` raises one when the data is not valid JSON or the template has a syntax error, and the message is the reason. `build` raises `InkyBuildError` (a subclass of `InkyError`) instead, which carries `.warnings`.

---

## Ruby

**Package:** `inky-email` on RubyGems
**Engine:** Native shared library via Fiddle
**Requires:** Ruby >= 2.7

### Install

```bash
gem install inky-email --pre
```

Or in your `Gemfile`:

```ruby
gem "inky-email", "~> 2.0.beta"
```

Inky 2 is in beta. RubyGems installs only stable versions unless you ask for a beta, so the command needs `--pre` and the version in the Gemfile needs `.beta` until 2.0 is final.

You also need the `libinky` shared library. Build from source:

```bash
cargo build -p inky-ffi --release
```

The library searches these paths automatically:
1. `target/release/` (development)
2. Bundled with the gem
3. `/usr/local/lib/`
4. `/usr/lib/`

### API

```ruby
require "inky"

# Transform
html = Inky.transform('<button href="#">Click</button>')
html = Inky.transform('<row><column>Content</column></row>', columns: 16)

# Transform + inline CSS
html = Inky.transform_inline('<style>...</style><button href="#">Click</button>')

# Transform with data merge
html = Inky.transform_with_data(
    '<button href="{{ url }}">{{ text }}</button>',
    '{"url": "https://example.com", "text": "Click"}'
)

# Hybrid output (fluid divs, with ghost tables for Outlook)
html = Inky.transform_hybrid('<row><column>Content</column></row>')

# Plain text for a multipart email
text = Inky.to_plain_text(html)

# Migrate
html = Inky.migrate('<columns large="6">Content</columns>')

# Migrate with details
result = Inky.migrate_with_details('<columns large="6">Content</columns>')
# result[:html]    => '<column lg="6">Content</column>'
# result[:changes] => ['<columns> -> <column>', ...]

# Validate
diagnostics = Inky.validate('<button>No href</button>')
# [{severity: "error", rule: "button-no-href", message: "...",
#   line: 1, column: 1, element: "<button>", fix: "..."}]

diagnostics = Inky.validate(html, fragment: true, disable: ["insecure-link"])

# The component reference and the rules
components = Inky.components
rules = Inky.rules
variables = Inky.variables   # [{ name: "primary-color", default: "#006bbb", group: "Global" }, ...]

# Version
puts Inky.version  # "2.0.0"
```

Passing a non-`String` (e.g. `nil`) to any function raises `TypeError` rather than segfaulting.

### Build

```ruby
require "inky"

begin
  result = Inky.build(
    File.read("src/emails/welcome.inky"),
    base_path: "src/emails",   # resolves layouts, includes, components, linked SCSS/CSS
    data: { user: { name: "Alice" } },
    hybrid: false,
  )
  puts result.html
  puts result.text          # nil unless plain_text: true was passed
  puts result.warnings
rescue Inky::BuildError => e
  puts e.message
  puts e.warnings           # non-fatal notes collected before the failure
end
```

`Inky.build(html, base_path: nil, **options)` returns a `BuildResult` struct (`html`, `text`, `warnings`, `components`) and raises `Inky::BuildError` on pipeline failure. See [Build Pipeline](#build-pipeline) for the option keys and `base_path` resolution rule.

### Errors

General functions raise `Inky::Error` (a `StandardError` subclass) if the native call fails. `transform_with_data` raises one when the data is not valid JSON or the template has a syntax error, and the message is the reason. `build` raises `Inky::BuildError` instead, which carries `#warnings`.

---

## Go

**Package:** `github.com/foundation/inky-go`
**Engine:** Native shared library via cgo
**Requires:** Go with cgo enabled; a C toolchain

The Go package is in its own repository. It needs a `libinky` of the same release: the functions for validate options, components and rules are in the library from 2.0.0-beta.12.

### Install

You need the `libinky` shared library installed where cgo's linker can find it:

```bash
cd /path/to/inky
cargo build -p inky-ffi --release

# macOS
cp target/release/libinky.dylib /usr/local/lib/

# Linux
sudo cp target/release/libinky.so /usr/local/lib/
sudo ldconfig
```

```bash
go get github.com/foundation/inky-go
```

### API

```go
import inky "github.com/foundation/inky-go"

// Transform
html := inky.Transform(`<button href="#">Click</button>`)
html16 := inky.TransformWithColumns(`<row><column>Wide</column></row>`, 16)

// Transform + inline CSS
inlined := inky.TransformInline(`<style>.button{background:blue}</style><button href="#">Click</button>`)

// Transform with data merge
merged, err := inky.TransformWithData(
    `<button href="{{ url }}">{{ text }}</button>`,
    `{"url": "https://example.com", "text": "Click"}`,
)
if err != nil {
    log.Fatal(err) // "Invalid data JSON: ..." or "Template parse error: ..."
}

// Migrate
migrated := inky.Migrate(`<columns large="6">Content</columns>`)
result, err := inky.MigrateWithDetails(`<columns large="6">Content</columns>`)
// result.HTML, result.Changes

// Validate
diagnostics, err := inky.Validate(`<button>No href</button>`)
// []Diagnostic{{Severity: "error", Rule: "button-no-href", Message: "...",
//   Line: 1, Column: 1, Element: "<button>", Fix: "..."}}

// Validate a part of an email, with a rule turned off
diagnostics, err = inky.ValidateWithOptions(html, &inky.ValidateOptions{
    Fragment: true,
    Disable:  []string{"insecure-link"},
})
// err is set for an option that is not valid, such as an unknown rule id

// Reference lists
components, err := inky.Components() // []ComponentInfo: Tag, Summary, Attributes, Example...
rules, err := inky.Rules()           // []RuleInfo: ID, Severity, Summary, Fix, WholeEmail
variables, err := inky.Variables()   // []VariableInfo: Name, Default, Group, Description

// Version
fmt.Println(inky.Version()) // "2.0.0"
```

### Build

```go
inlineCSS := false
result, err := inky.Build(
    templateHTML,
    "src/emails", // basePath — resolves layouts, includes, components, linked SCSS/CSS
    &inky.BuildOptions{
        InlineCSS: &inlineCSS,
        Data:      map[string]any{"user": map[string]any{"name": "Alice"}},
    },
)
if err != nil {
    var buildErr *inky.BuildError
    if errors.As(err, &buildErr) {
        fmt.Println(buildErr.Message)
        fmt.Println(buildErr.Warnings) // non-fatal notes collected before the failure
    }
    return err
}
fmt.Println(result.HTML)
fmt.Println(result.Text) // "" unless PlainText: true was set
fmt.Println(result.Warnings)
fmt.Println(result.Components) // []ComponentUse: Tag, Count, HTMLElement
```

A part of an email, with the component styles only and a theme:

```go
result, err := inky.Build(partHTML, "", &inky.BuildOptions{
    Fragment:         true,
    FrameworkCSSMode: inky.FrameworkCSSComponents,
    Variables:        map[string]string{"primary-color": "#F97318"},
})
```

`FrameworkCSSMode` is `FrameworkCSSFull`, `FrameworkCSSComponents` or `FrameworkCSSNone`. When it is set, the `FrameworkCSS` bool is not used.

`Build(html, basePath string, options *BuildOptions) (BuildResult, error)` returns a `*BuildError` on pipeline failure (satisfies the `error` interface; carries `.Warnings`). `BuildOptions.InlineCSS` and `.FrameworkCSS` are `*bool` — `nil` means "use the engine default (`true`)"; a pointer to `false` disables the feature. See [Build Pipeline](#build-pipeline) for the remaining option keys and the `basePath` resolution rule.

### Errors

`Transform`, `TransformInline`, `TransformHybrid`, `ToPlainText`, `Migrate`, and `Version` return bare strings with no error (a native failure yields an empty string). `TransformWithData` returns `(string, error)`: the error is set, and says why, when the data is not valid JSON or the template cannot be parsed or rendered. `MigrateWithDetails`, `Validate`, `Components` and `Rules` return `(T, error)` for JSON-decode failures. `ValidateWithOptions` also returns an error for an option that is not valid. `Build` returns `(BuildResult, error)`, where the error is `*BuildError` on pipeline failure.

---

## Building the Shared Library

PHP, Python, Ruby, and Go bindings all depend on the `libinky` shared library from `inky-ffi`. The PHP package includes it for macOS, Linux and Windows; the other bindings, and PHP on other systems, need it built or downloaded from the [GitHub release](https://github.com/foundation/inky/releases). To build it:

```bash
cd /path/to/inky
cargo build -p inky-ffi --release
```

This produces:
- **macOS:** `target/release/libinky.dylib`
- **Linux:** `target/release/libinky.so`
- **Windows:** `target/release/inky.dll`

For production, copy the library to a system path (`/usr/local/lib/`) or bundle it with your package. The Go binding's cgo `LDFLAGS` link against `/usr/local/lib` specifically (`-linky`), so `libinky` must live there (or on the linker's search path) for `go build`/`go test` to succeed — it can't be bundled inside the Go module.

## Building the WASM Module

The Node.js binding uses the WASM module from `inky-wasm`:

```bash
bin/build-node.sh
```

This builds the module with `wasm-pack` and copies `inky.js`, `inky.d.ts` and `inky_bg.wasm` into `bindings/node/`, next to the hand-written `index.js` wrapper.
