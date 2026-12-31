# Inky

Inky is a complete email framework that converts simple HTML into complex, responsive email-ready HTML. It includes a templating engine, built-in responsive CSS, CSS inlining, validation, and a CLI toolchain.

Written in Rust. Distributed as a CLI binary, WASM module, native shared library, and Rust crate — with official bindings for Node.js, PHP, Python, Ruby, and Go.

> Inky was formerly known as "Foundation for Emails." Starting with v2, everything is unified under the Inky brand.

Give Inky simple HTML like this:

```html
<container>
  <row>
    <column lg="6">Left</column>
    <column lg="6">Right</column>
  </row>
</container>
```

And get email-ready HTML like this:

```html
<table role="presentation" cellpadding="0" cellspacing="0" align="center" class="container">
  <tbody><tr><td>
    <table role="presentation" cellpadding="0" cellspacing="0" class="row">
      <tbody><tr>
        <th class="small-12 large-6 columns first">
          <table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><th>Left</th></tr></tbody></table>
        </th>
        <th class="small-12 large-6 columns last">
          <table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><th>Right</th></tr></tbody></table>
        </th>
      </tr></tbody>
    </table>
  </td></tr></tbody>
</table>
```

## Install

```bash
# Homebrew
brew install foundation/inky/inky

# Cargo
cargo install inky-cli

# npm (Node.js library, no CLI)
npm install @foundation/inky
```

## Quick Start

```bash
# Scaffold a new project
inky init my-email
cd my-email

# Build
inky build

# Watch for changes
inky watch
```

## Library & Bindings

The full build pipeline (layouts, includes, data merge, framework CSS, component transform, CSS inlining) isn't CLI-only — it's available in-process to PHP, Python, Ruby, and Go via `build()`/`Build()`, producing byte-identical output to `inky build`. See [Language Bindings](docs/bindings.md).

## What's New in v2

- **Rust rewrite** — fast, single binary, cross-platform
- **Modern syntax** — attributes over classes (`size="sm"` instead of `class="small"`)
- **31 components** — layout, buttons, cards, alerts, hero sections, social links, video, and more
- **CSS inlining** — built-in, enabled by default
- **SCSS framework** — responsive email styles with per-template variable overrides
- **Layouts & includes** — `<layout>`, `<include>`, custom `<ink-*>` components, and template variables
- **Validation** — catches missing alt text, Gmail clipping risks, Outlook issues
- **Data merging** — optional Jinja2-compatible data merge via MiniJinja (`--data data.json`)
- **Hybrid output** — `--hybrid` mode emits `<div>` layout with Outlook MSO ghost table fallbacks
- **Bulletproof buttons** — VML `<v:roundrect>` fallbacks for styled buttons in Outlook
- **Live preview** — `inky serve` starts a local dev server with auto-reload
- **Template friendly** — auto-preserves ERB, Jinja2, Handlebars, and other merge tag syntax
- **Plain text generation** — auto-generate `.txt` multipart email version (`--plain-text`)
- **Spam checker** — `inky spam-check` detects common spam triggers
- **33 validation rules** — links, accessibility, misspelled attributes and values, CSS and HTML that email clients do not support, Gmail clipping, spam detection. Each finding has a line, a column and a fix
- **Built for AI agents** — `inky components --json` and `inky rules --json` give the facts, every finding says how to fix it, and each package ships an `AGENTS.md`
- **Parts of an email** — `--fragment` and `--components-css` build a block for a system that has its own layout
- **Per-template data** — point `--data` at a directory to auto-pair JSON files with templates
- **Migration tool** — `inky migrate` converts v1 syntax to v2 automatically
- **Language bindings** — Node.js, PHP, Python, Ruby, Go

## Documentation

- **[Getting Started](docs/getting-started.md)** — Installation, CLI usage, first template
- **[Component Reference](docs/components.md)** — All 31 components with examples
- **[Style Reference](docs/styles.md)** — SCSS variables for colors, typography, layout, and more
- **[Email Development Guide](docs/email-guide.md)** — CSS support, Outlook quirks, images, testing, and best practices
- **[Email Client Compatibility](docs/compatibility.md)** — Support matrix across desktop, webmail, and mobile
- **[Data Merging](docs/data-merging.md)** — Merge JSON data into templates
- **[Hybrid Output](docs/hybrid-output.md)** — `<div>` layout with Outlook fallbacks
- **[Migration Guide](docs/migration.md)** — Upgrading from v1 to v2
- **[Guide for AI Agents](docs/agents.md)** — The rules for an agent that writes or edits templates
- **[Language Bindings](docs/bindings.md)** — Node.js, PHP, Python, Ruby, Go
- **[Troubleshooting](docs/troubleshooting.md)** — Common issues and how to fix them

## Examples

| Language | Repository |
|----------|------------|
| Node.js | [inky-example-node](https://github.com/foundation/inky-example-node) |
| PHP | [inky-example-php](https://github.com/foundation/inky-example-php) |
| Python | [inky-example-python](https://github.com/foundation/inky-example-python) |
| Ruby | [inky-example-ruby](https://github.com/foundation/inky-example-ruby) |
| Go | [inky-example-go](https://github.com/foundation/inky-example-go) |

## Building from Source

```bash
git clone https://github.com/foundation/inky.git
cd inky

# Build the CLI
cargo build -p inky-cli --release
# Binary at: target/release/inky

# Run tests
cargo test --workspace
```

## Architecture

| Crate | Purpose | Output |
|-------|---------|--------|
| `inky-core` | Core transformation engine | Rust library |
| `inky-cli` | Command-line tool | `inky` binary |
| `inky-wasm` | Browser/Node.js bindings (`inky` on npm) | `.wasm` module |
| `inky-ffi` | PHP/Python/Ruby/Go bindings | `.so` / `.dylib` / `.dll` |

## License

MIT
