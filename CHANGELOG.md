# Changelog

All notable changes to the Inky project will be documented in this file.

## Unreleased

### Added

- **The PHP package now includes the Inky engine.** `composer require foundation/inky` brings `libinky` with it for macOS (Apple silicon and Intel), Linux with glibc (x86-64 and ARM64), Alpine Linux (x86-64 and ARM64) and Windows (x86-64), so there is nothing to build or download. Before, the package looked for the library only in the Inky source tree, `/usr/local/lib` and `/usr/lib`. On other systems, set the new `INKY_LIB_PATH` environment variable to a library you built.
- **PHP: support for `ffi.enable=preload`, PHP's default.** The package ships a `preload.php` for `opcache.preload`, for servers that do not want to set `ffi.enable=true`.
- PHP: `Inky::transformWithData()`, `Inky::transformHybrid()` and `Inky::toPlainText()`. The documentation listed them, but the package did not have them. `DriverInterface` gains the matching methods, which custom drivers must add.
- PHP: `FfiDriver::whyUnavailable()` returns the reason FFI cannot be used, or `null`.
- Release downloads: `libinky` for Alpine Linux (`libinky-x86_64-unknown-linux-musl.tar.gz` and `libinky-aarch64-unknown-linux-musl.tar.gz`) and for Windows (`libinky-x86_64-pc-windows-msvc.tar.gz`, which holds `inky.dll`).

### Changed

- **The `libinky` downloads for Linux now need glibc 2.17 or newer.** The x86-64 build needed glibc 2.34, so it failed to load on AlmaLinux 8, Debian 11, Ubuntu 20.04 and Amazon Linux 2.
- The `libinky` downloads are about half the size (5 to 6 MB each): they are built with link-time optimization and for size, and without debug symbols. A render of a 40-row email took 2.5 ms, against 2.2 ms before.
- PHP: `FfiDriver::isAvailable()` no longer returns `true` when `ffi.enable=preload` and the code runs in a web request without the preload script. It did, and the first Inky call then failed with an `FFI\Exception`. The exception Inky throws in that case now says which `php.ini` setting to change.

### Fixed

- PHP: the "no driver available" error and the documentation no longer mention an `inky` PHP extension. There is none.

## 2.0.0-beta.11

### Security

- Update `css-inline` to 0.26. Versions before 0.22 wrote `class` attribute values into the inlined output without HTML-escaping them, so an escaped `"` in a `class` value could close the attribute and inject markup ([GHSA-jh54-c7gc-mvcc](https://github.com/Stranger6667/css-inline/security/advisories/GHSA-jh54-c7gc-mvcc)).
- Require `serde_json` 1.0.157, which fixes a stack overflow when parsing deeply nested JSON from untrusted input ([RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html)). Merge data passed to the bindings as a JSON string goes through this parser.
- Updated every dependency to its current release. The dependency tree no longer contains a package with a known advisory, and the unmaintained `fxhash` and `instant` crates are gone.

### Changed

- **Data merge now uses MiniJinja 3**, which follows Jinja2 more closely. Templates that rely on the old behavior render differently:
  - `round` rounds half to even: `{{ 2.5|round }}` is `2.0` (was `3.0`).
  - `title` no longer capitalizes after an apostrophe: `"don't stop"|title` is `Don't Stop` (was `Don'T Stop`), and `"O'Neil"|title` is `O'neil`.
  - `//` and `%` floor toward negative infinity: `7 // -2` is `-4` (was `-3`).
  - Division by zero is an error instead of `inf`.
  - `true is number` is now true.
  - A list or map printed directly uses single quotes: `['a', 'b']` (was `["a", "b"]`).
- Updated `css-inline` to 0.28, `scraper` to 0.29, `notify` to 9, `colored` to 3 and `cbindgen` to 0.29. Rendered output and the generated `inky.h` are unchanged.
- `inky watch` and `inky serve` rebuild everything when the file watcher reports that it dropped events, instead of missing those changes.
- **The npm package is now `@foundation/inky`.** Install it with `npm install @foundation/inky` and load it with `require("@foundation/inky")`. The unscoped `inky` package stays on Inky v1; the 2.0 betas published there (up to `2.0.0-beta.10`) get no further updates.
- `inky-core` no longer pulls in `clap` through the SCSS compiler. The compiler's command-line feature was enabled by default and unused, and it added the dependency to the core library and every language binding. Compiled CSS is unchanged.
- `PipelineError` is now `#[non_exhaustive]` — construct it with `PipelineError::new(error, warnings)` (fields remain publicly readable). Its `source()` now returns `None` per the `Error::source` convention, since `Display` already includes the underlying error's message (fixes double-printing in `anyhow`-style error chains); the underlying `InkyError` remains available via the `error` field.

### Fixed

- **The npm package now ships the documented Node.js API.** Earlier 2.0 betas published only the generated WASM module, so `require("inky")` exposed only its snake_case functions (`transform_inline`, `migrate_with_details`, …), and the documented `transformInline`, `migrateWithDetails` and `validate(html, { columns })` did not exist. The package entry point is now the `index.js` wrapper with its TypeScript definitions. The wrapper also gains `transformWithData` (which accepts an object or a JSON string), `transformHybrid` and `toPlainText`, which the docs described but it did not export.
- The docs no longer say `npm install -g inky` installs the `inky` command. The npm package is the Node.js library only.
- The troubleshooting guide no longer says SCSS needs the Dart Sass CLI. Inky compiles SCSS with a built-in compiler; the guide now lists the newer Sass color functions it does not support (`$space`, `color.channel()`, `color.to-space()`) and what to use instead ([#336](https://github.com/foundation/inky/issues/336)).
- **Bare style attributes on `<button>` now work.** `<button radius>`, `rounded`, `hollow`, `expand`, and `expanded` were documented and are what `inky migrate` writes when it converts v1 classes, but the engine only read classes — so the attribute was ignored (or leaked onto the `<a>` as `expand=""`) and a migrated button silently lost its styling. Each bare attribute now adds the class of the same name, and `expand`/`expanded` produce the full-width expander markup. A `radius` with a value (`radius="8"`) is still only the bulletproof VML corner radius; a bare `radius` on a bulletproof button uses the default 3px VML radius. ([#334](https://github.com/foundation/inky/issues/334))
- **The validator no longer treats tags inside `<raw>` as Inky components.** A plain `<button>` in a raw block was reported as `button-no-href`, an error, and a `<columns>` there as `v1-syntax`, although Inky leaves raw content untouched. The component checks (`v1-syntax`, `missing-container`, `button-no-href`, `mailto-in-button`, `video-no-src`, `hero-no-background`, `social-link-no-platform`) now skip raw blocks. The checks on plain HTML, such as `missing-alt` and the link checks, still cover them, because raw content reaches the email as written.
- `Inky::VERSION` in the Ruby gem and `inky.__version__` in the Python package now report the package version. Both said `2.0.0` through every beta.
- Removed links to `inky.email`, a domain the project does not own. The getting-started guide advertised an install script at `get.inky.email` that never existed — it now documents downloading the prebuilt binaries from GitHub Releases ([#333](https://github.com/foundation/inky/issues/333)). The README scaffolded by `inky init` and the PHP binding's "no driver available" error now link to https://www.foundationcss.com/inky.

## 2.0.0-beta.10

### Security

- **The dev server (`inky serve`) now binds to `127.0.0.1` by default** instead of `0.0.0.0`, which exposed rendered templates (including merged data) to the local network. Use the new `--host` flag to opt in to external access explicitly.

### Changed

- **The transform engine is now a single-pass DOM transform.** Previously each component was located in a freshly re-parsed document and spliced into the source string with regexes, re-parsing the whole document once per component. The engine now parses once, transforms the tree bottom-up (children before parents), and serializes once. Large templates transform in linear time instead of quadratic.
- `<center>` output no longer carries a `data-parsed=""` marker attribute, and attributes written on `<center>` itself are now preserved.
- Output for untouched markup is now re-serialized by the engine: entity escaping is normalized (e.g. a literal `&` becomes `&amp;`), attribute quoting is normalized to double quotes, and invalid table markup is corrected per the HTML5 parsing spec. Tag and attribute names are also normalized to lowercase (`<SPAN STYLE=...>` becomes `<span style=...>`). Use `<raw>` for content that must pass through byte-for-byte.
- Template merge tags placed directly between table rows (text position inside `<table>`/`<tbody>`) are relocated by HTML5 parsing rules — wrap row-level template logic in `<raw>`, which now survives those positions.
- **The full build pipeline now lives in `inky-core`** (`pipeline::Pipeline`, behind the new `pipeline` cargo feature): layout/include resolution, template data merge, framework SCSS compilation and injection, component transform, CSS inlining, and output cleanup. The CLI is now a thin shell over it, and library consumers can produce byte-identical output to `inky build`.
- `inky build`, `inky watch`, and `inky serve` share one build path. Watch and serve now: support a directory for `--data` (per-template JSON files, as their help text always claimed), print the same validation diagnostics as `inky build`, and on a template error keep the previous output instead of writing an empty file. `inky watch --plain-text` now actually writes `.txt` files.
- Template discovery skips the output directory, so `"src": ".", "dist": "dist"` no longer re-ingests built files (`dist/dist/dist/…`).
- `inky watch` and `inky serve` now exit with an error at startup when `--data` points to a missing or unparseable path, matching `inky build` (previously they warned and continued without data).
- `inky watch` and `inky serve` now honor `--bulletproof-buttons` (previously the flag was accepted but silently ignored by those two commands).
- **Library errors are now typed.** All fallible inky-core APIs return `InkyError` (a `thiserror` enum with `Include`/`Io`/`Template`/`Scss`/`CssInline` variants) instead of bare `String`s, and `pipeline::Pipeline::process` returns `PipelineError`, which carries the non-fatal warnings collected before the failure. Error *messages* are unchanged — only the types are breaking for library consumers. Implementors of the `IncludeResolver` trait must update `resolve` to return `Result<String, InkyError>` (wrap existing string errors in `InkyError::Include`).
- Build warnings (e.g. an unreadable linked SCSS file) are no longer lost when the build subsequently fails: all CLI commands now print collected warnings before the error.
- **The full build pipeline is now available to every binding.** New FFI export `inky_build(input, base_path, options_json)` runs layouts, includes, custom components, data merge, framework SCSS, CSS inlining, and output cleanup — identical to `inky build` — returning a JSON envelope with the built HTML, optional plain-text version, and collected warnings (present even when the build fails). PHP (`Inky::build`), Python (`inky.build`), Ruby (`Inky.build`), and Go (`inky.Build`) wrappers included. The WASM/Node binding does not yet expose the pipeline (no filesystem access; a resolver-callback design is planned).

### Fixed

- **Outlook no longer drops content after bulletproof buttons or `<not-outlook>` blocks.** The CLI's comment stripping preserved MSO conditional openers but removed their `<!--<![endif]-->` closers, leaving unclosed conditionals that Outlook fails on.
- **The FFI boundary can no longer abort the host process.** All C exports catch panics and null-check their arguments; invalid UTF-8 input is decoded lossily instead of silently producing an empty email. `Inky.transform(nil)` in Ruby now raises `TypeError` instead of segfaulting.
- **The Python and Ruby bindings no longer leak every returned string** — both now free engine-allocated strings via `inky_free` (long-running workers previously grew memory on every render).
- The tracked PHP header stub is regenerated from cbindgen on every build, so it can no longer drift from the actual C ABI (it had been missing three exported functions).
- Fixed panics on ordinary non-ASCII content: byte-offset slicing in validation snippets, hex color parsing (`#aé` no longer crashes), and CSS/reload-script injection around multibyte characters.
- `inky init` now refuses to overwrite existing files (pre-flight check before any write) and warns on symlink failures instead of aborting mid-scaffold.
- Literal `$` in template content, layout variable values, custom-component slot content, or included files is no longer mangled by layout/include/component substitution (regex replacement-string expansion — e.g. `$17.00` parsed as a capture-group reference — is now disabled for user content via `regex::NoExpand`).
- A capitalized component tag (`<Button>`) no longer silently halts transformation of the entire document.
- Component tag names inside attribute values (e.g. `title="see <button>"`) are no longer transformed.
- An HTML comment between columns no longer breaks grid width math.
- Components inside `<outlook>` / `<not-outlook>` are now transformed.
- Self-closing component tags (`<spacer/>`) no longer swallow the content after them.
- Attributes like `data-parsed-mode` are no longer corrupted by internal marker cleanup.
- `<raw>` now protects `<image>` tags from preprocessing.
- Template merge tags used in attribute position (`<row <%= attrs %>>`) now survive the transform.
- **`inky migrate` was rewritten on a real tag scanner and can no longer corrupt templates.** Previously it was regex-based and could silently drop attributes that appeared after `class="..."` on `<callout>`/`<menu>`, mangle attribute values containing `/` or `>`, rewrite `data-large`/`data-class`-style attribute names and even attribute *values* that looked like `large=`, and skip uppercase tags. Migration now parses each tag properly: attributes are never dropped or reordered beyond the documented class→attribute conversions, matching is case-insensitive, byte-for-byte formatting is preserved everywhere except the tags actually migrated, and v1 syntax inside HTML comments, `<raw>` blocks, `<script>`/`<style>`/`<textarea>`/`<title>` content, and ERB `<% %>` tags is now correctly left alone.

## 2.0.0-beta.9

### Changed

- **`theme.scss` now compiles as real SCSS.** User theme files are concatenated with the framework and handed to the compiler as a single unit, replacing the regex-based variable scraper. Maps, `@each` loops, mixins, custom selectors, and anything else valid in SCSS now works — previously only simple `$var: value;` overrides were honored and everything else was silently dropped. Framework SCSS switched from `@use`/`@forward` to `@import` so user variables override framework `!default` values without needing explicit `with (...)` syntax.
- **Unified SCSS source tree.** The orphaned root `/scss/` tree has been removed. `crates/inky-cli/scss/` is now the single source of truth, matching what `Cargo.toml`'s `include` field already shipped.

### Fixed

- **`bindings/node/package.json` no longer drifts after each `runtests` run.** Added `repository` field to `crates/inky-wasm/Cargo.toml` so `wasm-pack build` emits it into the generated `package.json` instead of stripping it.

## 2.0.0-beta.8

### Fixed

- I give up on OIDC auth for NPM. Moving to tokens even though they expire every 90 days.

## 2.0.0-beta.7

### Fixed

- Another attempt at fixing the NPM publish via Github Actions. I really love the NPM ecosystem so much. It's just so user friendly!


## 2.0.0-beta.6

### Fixed

- Another attempt at fixing the NPM publish via Github Actions.


## 2.0.0-beta.5

### Fixed

- **Media queries preserved in output.** CSS `@media` rules (responsive breakpoints, dark mode) were being silently dropped during CSS inlining. They are now correctly preserved in a `<style>` block.
- **NPM package name.** The WASM crate has been renamed from `inky-wasm` to `inky` so that `wasm-pack build` generates the correct npm package name directly, eliminating the need for post-build patching.

### Changed

- **Minified CSS output.** Inline `style` attributes are now minified (no spaces after colons), and the framework SCSS compiles in compressed mode. This reduces email size and helps stay under Gmail's 102KB clipping limit.
- **HTML comments stripped.** Regular HTML comments are removed from build output. MSO conditional comments (`<!--[if mso]>`) are preserved.
- **Dead vendor prefixes removed.** Removed `-moz-box-sizing`, `-webkit-box-sizing`, `-ms-text-size-adjust`, `-moz-hyphens`, and `-ms-interpolation-mode` from the framework CSS. Kept `-webkit-text-size-adjust` and `-webkit-hyphens` which are still needed for iOS Mail.
- **Code refactoring.** Major internal cleanup: split `validate.rs` into modules, extracted shared helpers, introduced `BuildContext` struct, replaced component dispatch with data-driven table, converted static regexes to `LazyLock`, and deduplicated ~500 lines across the CLI.

## 2.0.0-beta.4

### Changed

- **NPM Package** The npm package will continue to use `inky` instead of `inky-wasm`


## 2.0.0-beta.3

### Changed

- **Deployment Automation** I did quite a bit of work on the release automation. This build has no new features from beta 2. But I want to test the release automation.


## 2.0.0-beta.2

### Added

- **AI agent support for scaffolded projects.** `inky init` now generates an `AGENT.md` file with project conventions, component syntax, and command reference for AI coding assistants. Symlinks are created for auto-discovery by Claude Code (`CLAUDE.md`), Cursor (`.cursorrules`), and GitHub Copilot (`.github/copilot-instructions.md`).
- **`--json` flag** for `build`, `validate`, and `spam-check` commands. Outputs structured JSON with file results, diagnostics (severity, rule, message), and a summary with error/warning counts. Useful for CI pipelines, editor integrations, and AI agents.
- **Stdin support for `validate` and `spam-check`.** Both commands now read from stdin when no input path is given, matching the existing `build` command behavior. Example: `echo '<img src="x.jpg">' | inky validate --json`
- **`serialize` feature in `inky-core`** for optional serde support on `Diagnostic` and `Severity` types.

### Changed

- Repository and readme metadata added to all crate manifests for crates.io.
- SCSS files moved into `inky-cli` crate for self-contained crates.io packaging.

## 2.0.0-beta.1

Complete rewrite of Inky in Rust. Inky v2 is a ground-up reimplementation that replaces the original Node.js package with a fast, portable Rust core distributed as a CLI binary, WASM module, native shared library, and Rust crate.

### Highlights

- **Rewritten in Rust** with a single-pass component transformation engine.
- **27 email components** covering layout, content, media, navigation, and utilities.
- **Modern v2 syntax** using attributes instead of classes (`size="large"` instead of `class="large"`), with full v1 backward compatibility.
- **Built-in CSS inlining** enabled by default.
- **SCSS framework** with per-template variable overrides via `<style type="text/scss">` or `<link rel="stylesheet">`.
- **Layouts, includes, and custom components** for template composition. Custom `<ink-*>` tags resolve to component files with parameter passing and `<yield>` content injection.
- **Data merging** with Jinja2-compatible syntax (powered by MiniJinja). Supports per-template JSON data files.
- **22 validation rules** checking accessibility, rendering quirks (Gmail clipping, Outlook CSS), spam triggers, and more.
- **Hybrid output mode** generating `<div>` layouts with MSO ghost table fallbacks for modern email clients.
- **Bulletproof buttons** with VML fallbacks for Outlook.
- **Plain text generation** for multipart email.
- **Live preview server** (`inky serve`) with auto-reload on file changes.
- **File watcher** (`inky watch`) with intelligent partial/layout dependency tracking.
- **Spam checker** (`inky spam-check`) for common spam trigger detection.
- **v1 to v2 migration tool** (`inky migrate`) with automatic syntax conversion.
- **Project scaffolding** (`inky init`) with working example templates.
- **Template-friendly** — auto-detects and preserves Handlebars, ERB, Jinja2, Twig, Blade, Mailchimp, and Salesforce merge tag syntax.
- **Cross-platform** — runs on macOS, Linux, and Windows.

### Distribution

- **CLI binary** (`inky`) via Homebrew, npm, cargo, and direct download.
- **WASM module** (`inky` on npm) for browser and Node.js.
- **Native shared library** (`inky-ffi`) with C FFI bindings.
- **Language bindings** for Node.js, PHP, Python, Ruby, and Go.

### CLI Commands

- `inky build` — Transform templates to email-safe HTML.
- `inky validate` — Check templates for common issues.
- `inky spam-check` — Detect spam triggers.
- `inky migrate` — Convert v1 syntax to v2.
- `inky init` — Scaffold a new project.
- `inky watch` — Watch and auto-rebuild on changes.
- `inky serve` — Live preview dev server.
