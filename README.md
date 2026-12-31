<p align="center">
  <img src="https://raw.githubusercontent.com/foundation/inky/develop/.github/assets/inky.png" alt="Inky the squid, the mascot of the framework" width="80" height="100">
</p>

# Inky

**An email framework that turns simple HTML into the table markup mail clients need. By [Foundation](https://foundationcss.com).**

> **Foundation for Emails users:** this repository is now Inky. Starting with v2, the framework, its stylesheet and its tools are one project under one name. Inky 1 continues on the [`master` branch](https://github.com/foundation/inky/tree/master), and `inky` on npm is version 1. The [migration guide](docs/migration.md) and `inky migrate` take a v1 template to v2.

## Status

Inky 2 is in beta. Tags, attributes and options can still change before `2.0.0`. The [changelog](CHANGELOG.md) names every change.

## What Inky is

Inky is a language for email, the engine that builds it, and the tools around both. It is written in Rust and runs as a CLI, a WASM module and a native library, with packages for Node.js, PHP, Python, Ruby and Go.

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

- **One language for every mail client.** 31 components: a grid, buttons, callouts, cards, alerts, a hero, social links, video and more. You write `<button size="sm">`; Inky writes the tables.
- **A whole build.** Layouts, includes, your own `<ink-*>` components, data merging, a stylesheet with variables, CSS inlining and a plain text version, in one command.
- **Outlook is handled.** Bulletproof buttons and background images get VML, `--hybrid` writes `<div>` layout with ghost tables, and the dark mode rules cover Outlook too.
- **It checks the email.** 33 validation rules: links, alt text, misspelled attributes and values, CSS and HTML that mail clients do not support, Gmail clipping, spam triggers. Each finding has a line, a column and a fix.
- **It keeps your merge tags.** ERB, Jinja2, Handlebars and the tags of sending platforms pass through as written.
- **The same engine in every language.** The CLI and the packages run the same Rust code, so a template builds the same way from the shell and from your application.
- **One brand with Yeti.** Sizes are `xs`, `sm`, `md` and `lg`, colors are `primary`, `secondary`, `success`, `warning` and `alert`, and the default colors are those of [Yeti](https://www.foundationcss.com/yeti/), the Foundation framework for sites.
- **Legible to agents and editors.** `inky components --json` and `inky rules --json` give the facts, each package ships an `AGENTS.md`, and `inky components --format html-data` gives an editor completion.

## What Inky is not

Not a service that sends email. Not a visual editor. Not a way to make flexbox, grid or web fonts work in a mail client that lacks them: Inky writes the tables and inline styles those clients need, and `inky validate` names what a client will not show.

## Email client support

Inky writes for the clients in the [compatibility table](docs/compatibility.md): Apple Mail, Gmail, Outlook for Windows with its Word engine, Outlook.com, Yahoo Mail and the phone apps. Where a client lacks a feature, the email falls back: the Gmail app for Android does not read media queries, so it shows the large layout.

## Try it today

```bash
# Homebrew
brew install foundation/inky/inky

# Cargo
cargo install inky-cli --version "^2.0.0-beta"

# npm (Node.js library, no CLI)
npm install @foundation/inky@beta
```

Inky 2 is in beta, so Cargo and npm need the version named: a plain `cargo install inky-cli` finds no version, and a plain `npm install @foundation/inky` installs an older beta.

Scaffold a project, build it, and watch it while you write:

```bash
inky init my-email
cd my-email
inky build
inky watch
```

`inky serve` shows the email in a browser and reloads it on every change. `inky validate` checks it.

To build from your own code, see [Language Bindings](docs/bindings.md): `build()` runs the whole pipeline (layouts, includes, data merge, stylesheet, components, CSS inlining) in PHP, Python, Ruby, Go and Node.js.

For completion of the tags and attributes in VS Code, PhpStorm and WebStorm, see [Editor Completion](docs/getting-started.md#editor-completion).

## Documentation

- **[Getting Started](docs/getting-started.md)**: Installation, CLI usage, first template
- **[Component Reference](docs/components.md)**: All 31 components with examples
- **[Style Reference](docs/styles.md)**: SCSS variables for colors, typography, layout, and more
- **[Email Development Guide](docs/email-guide.md)**: CSS support, Outlook quirks, images, testing, and best practices
- **[Email Client Compatibility](docs/compatibility.md)**: Support matrix across desktop, webmail, and mobile
- **[Data Merging](docs/data-merging.md)**: Merge JSON data into templates
- **[Hybrid Output](docs/hybrid-output.md)**: `<div>` layout with Outlook fallbacks
- **[Migration Guide](docs/migration.md)**: Upgrading from v1 to v2
- **[Guide for AI Agents](docs/agents.md)**: The rules for an agent that writes or edits templates
- **[Language Bindings](docs/bindings.md)**: Node.js, PHP, Python, Ruby, Go
- **[Troubleshooting](docs/troubleshooting.md)**: Common issues and how to fix them
- **[Changelog](CHANGELOG.md)**: What each version changed

## Examples

| Language | Repository |
|----------|------------|
| Node.js | [inky-example-node](https://github.com/foundation/inky-example-node) |
| PHP | [inky-example-php](https://github.com/foundation/inky-example-php) |
| Python | [inky-example-python](https://github.com/foundation/inky-example-python) |
| Ruby | [inky-example-ruby](https://github.com/foundation/inky-example-ruby) |
| Go | [inky-example-go](https://github.com/foundation/inky-example-go) |

## Contributing

Bugs and proposals go to [Issues](https://github.com/foundation/inky/issues).

```bash
git clone https://github.com/foundation/inky.git
cd inky

# Build the CLI
cargo build -p inky-cli --release
# Binary at: target/release/inky

# Run tests
cargo test --workspace
```

| Crate | Purpose | Output |
|-------|---------|--------|
| `inky-core` | The engine: components, stylesheet, build, validation | Rust library |
| `inky-cli` | Command-line tool | `inky` binary |
| `inky-wasm` | Node.js package (`@foundation/inky` on npm) | `.wasm` module |
| `inky-ffi` | PHP, Python, Ruby and Go packages | `.so` / `.dylib` / `.dll` |

The component registry (`crates/inky-core/src/components/registry.rs`) is the one list of tags and attributes. Two scripts write what is made from it or copied: `bin/sync-docs.sh` writes the attribute tables of `docs/components.md`, and `bin/sync-agents.sh` copies `docs/agents.md` into each package.

## License

MIT
