---
raw: true
title: "Installation & Usage"
description: "Install Inky via Homebrew, npm, or Cargo. Scaffold an email project, build templates, and preview with live reload."
nav_group: "Getting Started"
nav_order: 1
---

# Getting Started

## Installation

### Homebrew (macOS/Linux)

```bash
brew install foundation/inky/inky
```

### npm (Node.js library)

```bash
npm install @foundation/inky@beta
```

Inky 2 is in beta. npm keeps the newest beta under the tag `beta`, so `@beta` always installs it. Until 2.0 is final, a plain `npm install @foundation/inky` installs the newest beta too.

The npm package is the Node.js library. It does not install the `inky` command; use Homebrew, Cargo or a direct download for that. See [Language Bindings](bindings.md#nodejs) for the API.

### Cargo (from source)

```bash
cargo install inky-cli --version "^2.0.0-beta"
```

Inky 2 is in beta. Cargo installs only stable versions unless you name the beta, so a plain `cargo install inky-cli` finds no version until 2.0 is final.

### Direct download

Prebuilt binaries for macOS, Linux, and Windows are attached to every [GitHub release](https://github.com/foundation/inky/releases). Download the archive for your platform, extract it, and put `inky` on your `PATH`:

| Platform | Archive |
|----------|---------|
| macOS (Apple Silicon) | `inky-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `inky-x86_64-apple-darwin.tar.gz` |
| Linux (x86_64) | `inky-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (ARM64) | `inky-aarch64-unknown-linux-gnu.tar.gz` |
| Windows (x86_64) | `inky-x86_64-pc-windows-msvc.zip` |

```bash
# Example: macOS on Apple Silicon
curl -fsSL https://github.com/foundation/inky/releases/latest/download/inky-aarch64-apple-darwin.tar.gz | tar xz
sudo mv inky /usr/local/bin/
```

## Your First Email

### 1. Scaffold a project

```bash
inky init my-email
cd my-email
```

This creates:

```sh
my-email/
├── inky.config.json
├── AGENT.md
├── CLAUDE.md → AGENT.md
├── .cursorrules → AGENT.md
├── .github/
│   └── copilot-instructions.md → AGENT.md
├── src/
│   ├── layouts/
│   │   └── default.html
│   ├── styles/
│   │   └── theme.scss
│   ├── partials/
│   │   ├── header.inky
│   │   └── footer.inky
│   ├── components/
│   │   └── cta.inky
│   └── emails/
│       └── welcome.inky
├── data/
│   └── welcome.json
└── dist/
```

`AGENT.md` contains project conventions and component syntax for AI coding assistants. The symlinks (`CLAUDE.md`, `.cursorrules`, `copilot-instructions.md`) ensure the instructions are auto-discovered by Claude Code, Cursor, and GitHub Copilot respectively.

### 2. Edit your template

```html
<!-- src/emails/welcome.inky -->
<layout src="../layouts/default.html" title="Welcome!" preheader="Thanks for joining.">
<container>
  <row>
    <column sm="12" lg="12">
      <h1>Welcome!</h1>
      <p>We're glad you're here.</p>
      <button href="https://example.com/get-started">Get Started</button>
    </column>
  </row>
</container>
```

### 3. Build

```bash
inky build
```

Output goes to `dist/`. That's it.

## CLI Commands

### `inky build`

Transform `.inky` and `.html` files into email-ready HTML.

```bash
# Single file (auto-outputs .html alongside .inky)
inky build email.inky

# Single file to specific output
inky build email.inky -o output.html

# Directory to directory
inky build src/ -o dist/

# Pipe from stdin
echo '<button href="#">Click</button>' | inky build

# Skip CSS inlining (on by default)
inky build email.inky --no-inline-css

# Skip framework CSS injection
inky build email.inky --no-framework-css

# Component styles only: no typography and no page styles
inky build email.inky --components-css

# Set theme variables without a stylesheet
inky build email.inky --var primary-color=#ff6600 --var global-radius=6px

# Build a part of an email: no <html>, <head> or <body> in the output
inky build part.inky --fragment --components-css

# Keep only the rules for the classes the email uses, and write the
# CSS that cannot be inlined to part.css
inky build part.inky -o part.html --fragment --components-css --trim-css --separate-css

# Custom column count (default: 12)
inky build email.inky --columns 16

# Strict mode -- exit 1 on warnings
inky build src/ -o dist/ --strict

# Turn validation rules off for this build
inky build src/ -o dist/ --disable spam-missing-unsubscribe,insecure-link

# Hybrid output (div + MSO ghost tables)
inky build email.inky --hybrid

# Generate plain text version alongside HTML
inky build src/ -o dist/ --plain-text

# Use per-template data files (data/welcome.json for src/welcome.inky)
inky build src/ -o dist/ --data data/

# VML bulletproof buttons for Outlook
inky build email.inky --bulletproof-buttons

# JSON output (for AI agents and scripts)
inky build email.inky --json
echo '<button href="#">Hi</button>' | inky build --json
```

### `inky watch`

Rebuild automatically on file changes.

```bash
inky watch src/emails -o dist

# Per-template data files, same as `inky build --data data/`
inky watch src/emails -o dist --data data/
```

Watches all `.inky` and `.html` files, plus any referenced partials and layouts. When a partial or layout changes, all templates rebuild. When a single template changes, only that file rebuilds. `watch` and `serve` accept the same build flags as `build` (`--data`, `--columns`, `--hybrid`, `--bulletproof-buttons`, `--no-inline-css`, `--no-framework-css`, `--components-css`, `--var`, `--disable`, `--fragment`, `--trim-css` and `--separate-css`), print the same validation diagnostics, and exit with an error at startup if `--data` points to a missing or unparseable path. If a rebuild fails after a file change, the previous output is kept rather than replaced with an empty file. If the data cannot be read after a change, the error is printed and the templates keep the last data that was read.

### `inky validate`

Check templates for common email issues.

```bash
inky validate email.inky
inky validate src/

# Pipe from stdin
echo '<img src="photo.jpg">' | inky validate

# JSON output
inky validate src/ --json
echo '<img src="photo.jpg">' | inky validate --json

# Fail on warnings too
inky validate src/ --strict

# Turn rules off (repeat the flag, or separate ids with commas)
inky validate src/ --disable spam-missing-unsubscribe

# Validate a part of an email: skips the rules for a whole email
inky validate part.inky --fragment
```

Each finding gives the file, line and column, the rule, and how to fix it:

```
  warn email.inky:12:5 [missing-alt] Image missing alt text — hurts accessibility and shows broken icon when images are blocked
       fix: Add an alt attribute. Use alt="" for a decorative image.
```

There is one finding for each element, so three images without `alt` give three findings with three positions. The fix is printed once for each file.

| Rule | Severity | What it checks |
|------|----------|----------------|
| `v1-syntax` | warning | Deprecated v1 syntax |
| `unknown-tag` | warning | A tag that is neither HTML nor an Inky component, usually a misspelled one. The fix names the nearest tag |
| `unknown-attribute` | warning | An attribute on a component that the component does not read, such as `<button colr="alert">` or `<column offset="2">`. The fix names the nearest attribute, or lists the ones the component reads |
| `unknown-value` | warning | A word that an attribute does not take, such as `<button size="huge">` or `<callout color="info">`. The fix names the nearest word and lists the ones the attribute takes |
| `unsupported-css` | warning | CSS in a `style` attribute or a `<style>` block of the template that major email clients do not support: flexbox, grid, `gap`, `position`, `var()`, `calc()`, `rem` and more. The finding names the clients |
| `unsupported-html` | warning | An element or an image format that major email clients do not show: `<picture>`, `<svg>`, `<audio>`, `<form>`, `<object>`, a WebP or AVIF image, an image as base64. The finding names the clients |
| `column-size` | warning | A column size that is not a whole number between 1 and the number of grid columns |
| `video-no-src` | error | `<video>` without `src` |
| `hero-no-background` | warning | `<hero>` without `background` |
| `invalid-color` | warning | A color attribute of a component (`color`, `text-color`, `bg-color`, `background`) whose value is not a CSS color, such as `<badge color="success">` |
| `social-link-no-platform` | warning | `<social-link>` without `platform` |
| `generic-link-text` | warning | Link text such as "click here" |
| `missing-alt` | warning | Images without `alt` text |
| `generic-alt` | warning | Generic alt text like "image", "logo", or single character |
| `button-no-href` | error | Buttons without `href` |
| `empty-link` | error/warning | Empty href (error) or placeholder `#` href (warning) |
| `insecure-link` | warning | Links using `http://` instead of `https://` |
| `bad-shortlink` | warning | URL shorteners that get blocked (bit.ly, youtu.be, t.co, etc.) |
| `mailto-in-button` | warning | `mailto:` href on a `<button>` component |
| `missing-container` | warning | No `<container>` element, so nothing sets the width of the email. A page with a layout table of its own is not reported. (skipped with `--fragment`) |
| `missing-lang` | warning | `<html>` without a `lang` attribute (skipped with `--fragment`) |
| `missing-preheader` | warning | No preheader text (skipped with `--fragment`) |
| `gmail-clipping` | warning/error | HTML approaching or exceeding Gmail's 102KB clip limit |
| `style-block-too-large` | warning | `<style>` > 16KB (Gmail strips entire block) |
| `img-no-width` | warning | Images without `width` (breaks Outlook) |
| `deep-nesting` | warning | Tables nested > 8 levels |
| `low-contrast` | warning | Text/background color fails WCAG AA contrast ratio |
| `gmail-strips-class` | warning | Class names with `.` or `:` that Gmail strips |
| `spam-all-caps` | warning | Over 20% of text is ALL CAPS |
| `spam-exclamation` | warning | Three or more consecutive exclamation marks |
| `spam-image-heavy` | warning | High image-to-text ratio (skipped with `--fragment`) |
| `spam-missing-unsubscribe` | warning | No unsubscribe link found (skipped with `--fragment`) |
| `spam-suspicious-phrases` | warning | 3+ common spam trigger phrases detected |

Exit code: `0` when no file has an error; `1` when a file has an error or fails to process. Warnings do not change the exit code unless you add `--strict`, which makes any finding exit `1`. `inky build --strict` works the same way for the findings of a build.

To turn rules off for a whole project, or to treat every template as a fragment, use `disable_rules` and `fragment` in the [configuration file](#configuration-file).

#### Which clients support what

`unsupported-css` and `unsupported-html` say which email clients fail what you wrote:

```
  warn email.inky:7:3 [unsupported-css] gap is not supported in Outlook (Windows) and Yahoo Mail
       fix: Use a <spacer> between rows and the gutter of a <column> between columns.
```

The clients come from the data of [Can I email](https://www.caniemail.com/), for Apple Mail, Gmail, Outlook, Yahoo Mail and Samsung Email. A client fails a feature when its newest version does not support it at all. Partial support counts as support.

- The rules read what you wrote: the `style` attributes, the `<style>` blocks and the tags of the template. They do not read a stylesheet in a file of its own, and they do not read the CSS and the markup that Inky writes.
- Content inside `<not-outlook>`, and CSS inside a media query, does not reach Outlook for Windows. A feature that only Outlook for Windows fails is not reported there, so `display: flex` inside `<not-outlook>` is fine.
- Content inside `<raw>` is not checked.
- Only features that break an email are in the list. A feature that a client leaves out with no harm, such as `border-radius` or `box-shadow`, is not.

### `inky rules`

List the validation rules, or explain one.

```bash
inky rules                 # every rule with its severity
inky rules missing-alt     # what the rule checks and how to fix it
inky rules --json          # the list for a program
```

### `inky variables`

List the variables of the stylesheet, or show one. These are the names that `--var` and the `variables` key of the configuration file take.

```bash
inky variables                 # every variable with its default, by group
inky variables primary-color   # one variable
inky variables --json          # the list for a program
```

### `inky components`

List the components, or show one with its attributes and an example. This is the [Component Reference](components.md), built into the command.

```bash
inky components              # every tag, one line each
inky components blockquote   # attributes, defaults and an example
inky components --json       # the list for a program
inky components --format html-data   # completion for VS Code
inky components --format web-types   # completion for PhpStorm and WebStorm
```

Each entry says whether the tag is new in v2 (`since`), whether it is also a standard HTML tag that Inky takes over (`html_element`), and which other names it has (`aliases`).

### `inky serve`

Start a local dev server with live preview and auto-reload.

```bash
inky serve src/emails
inky serve src/emails --port 8080
inky serve src/emails --data data.json

# Expose to your local network (off by default)
inky serve src/emails --host 0.0.0.0
```

Opens an index page at `http://127.0.0.1:3000` listing all templates. Click any template to preview the rendered output. Edits to source files or data automatically trigger a browser reload.

By default the server binds to `127.0.0.1`, so it's only reachable from the machine running it — rendered templates (including any merged `--data`) aren't exposed to your network. Pass `--host 0.0.0.0` to opt in to external access explicitly; `inky serve` prints a warning when you do.

### `inky spam-check`

Check templates for common spam triggers.

```bash
inky spam-check email.inky
inky spam-check src/

# Pipe from stdin
echo '<p>FREE MONEY!!!</p>' | inky spam-check

# JSON output
inky spam-check src/ --json
echo '<p>FREE MONEY!!!</p>' | inky spam-check --json
```

Checks for ALL CAPS text, excessive exclamation marks, high image-to-text ratio, missing unsubscribe link, and common spam trigger phrases. Exit code `1` if any issues found.

### `inky migrate`

Convert v1 syntax to v2. See the [Migration Guide](migration.md). Migrate also prints a note for each standard HTML tag that became a component in v2 (`<blockquote>`, `<video>`), because it cannot know whether you want the component or the plain tag.

```bash
inky migrate email.inky             # preview to stdout
inky migrate src/ -o migrated/      # directory to directory
inky migrate src/ --in-place        # rewrite files in-place
```

### `inky init`

Scaffold a new project.

```bash
inky init my-project
```

The project gets an `AGENT.md` with the rules for an AI agent that edits the templates, linked as `AGENTS.md`, `CLAUDE.md`, `.cursorrules` and `.github/copilot-instructions.md`. The same rules are in the [guide for AI agents](agents.md).

## CSS

### Framework CSS

Inky includes a built-in SCSS framework for responsive email styles. It is injected automatically during build. Override variables in your layout (see the full [Style Reference](styles.md) for all available variables):

```html
<!-- Inline SCSS overrides -->
<style type="text/scss">
$primary-color: #ff6600;
$body-font-family: Georgia, serif;
</style>

<!-- Or link to an external file -->
<link rel="stylesheet" href="theme.scss">
```

Disable with `--no-framework-css`. Use `--components-css` for the component styles without the page and typography rules, and `--var name=value` to set a variable from the command line (see [Style Reference](styles.md#variables-without-a-stylesheet)).

### CSS Inlining

CSS inlining is **on by default**. It moves `<style>` blocks and `<link>` stylesheets into inline `style` attributes. Media queries and at-rules that can't be inlined are preserved in a `<style>` block at the end of the `<head>`, where Gmail reads it. A fragment has no `<head>`, so its block comes after its markup.

```bash
# Default behavior: transform + inline
inky build email.inky

# Skip inlining
inky build email.inky --no-inline-css
```

## Layouts and Includes

### Layouts

A layout wraps your emails in shared HTML. Use `<yield>` where content should go:

```html
<!-- src/layouts/default.html -->
<!DOCTYPE html>
<html lang="en">
<head>
  <meta http-equiv="Content-Type" content="text/html; charset=utf-8">
  <meta name="viewport" content="width=device-width">
  <title>$title|$</title>
</head>
<body>
  <span class="preheader">$preheader|$</span>
  <page>
    <yield>
  </page>
</body>
</html>
```

Reference it from your email:

```html
<layout src="../layouts/default.html" title="Hello" preheader="Quick update">
<container>
  <row><column>Content here</column></row>
</container>
```

### Includes (Partials)

```html
<include src="../partials/header.inky" logo="https://example.com/logo.png">

<container>
  <row><column>Email body</column></row>
</container>

<include src="../partials/footer.inky">
```

Partials can include other partials (max depth: 10).

### Custom Components

Create reusable components with the `ink-` prefix. Any tag like `<ink-NAME>` resolves to the file `components/NAME.inky` in your project.

**Define a component** (`src/components/cta.inky`):

```html
<row>
  <column sm="12" lg="12">
    <center>
      <button href="$href$" class="$color|primary$">$text|Learn More$</button>
    </center>
    <yield>
  </column>
</row>
```

**Use it in your email:**

```html
<ink-cta href="https://example.com" text="Get Started">
  <p>Extra content below the button</p>
</ink-cta>
```

- Attributes become template variables (`$href$`, `$text$`, `$color$`)
- Inner content replaces `<yield>` in the component
- Self-closing works too: `<ink-cta href="https://example.com" />`
- Components can nest inside other components
- Variable defaults use the `$name|default$` syntax
- Max nesting depth: 10 (prevents circular references)

Configure the components directory in `inky.config.json`:

```json
{
  "components": "src/components"
}
```

The default directory is `components` relative to the input file.

### Template Variables

Pass variables as attributes on `<layout>` and `<include>` tags. Use `$name$` placeholders inside the referenced file:

```html
$title$              <!-- required, left as-is if not provided -->
$title|My Email$     <!-- falls back to "My Email" -->
$preheader|$         <!-- falls back to empty string -->
```

## Data Merging

Inky can merge JSON data into your templates using `--data`:

```bash
inky build email.inky --data data.json
```

```json
{"user": {"name": "Alice"}, "cta_url": "https://example.com"}
```

```html
<button href="{{ cta_url }}">Hello {{ user.name }}!</button>
```

This is off by default — without `--data`, merge tags pass through untouched. See the full [Data Merging](data-merging.md) guide.

## Template-Friendly

Inky auto-detects and preserves common template syntaxes. No `<raw>` tags needed:

| Syntax | Languages |
|--------|-----------|
| `{{ variable }}` | Handlebars, Mustache, Jinja2, Twig, Blade |
| `<%= expression %>` | ERB, EJS |
| `<% code %>` | ERB, EJS, ASP |
| `{% tag %}` | Jinja2, Twig, Nunjucks, Django |
| `${expression}` | ES6 template literals |
| `*\|MERGE_TAG\|*` | Mailchimp |
| `%%variable%%` | Salesforce Marketing Cloud |

## JSON Output

The `build`, `validate`, and `spam-check` commands support `--json` for machine-readable output. This is useful for CI pipelines, editor integrations, and AI agents.

```bash
inky validate src/ --json
```

```json
{
  "files": [
    {
      "path": "src/emails/welcome.inky",
      "diagnostics": [
        {
          "severity": "warning",
          "rule": "missing-alt",
          "message": "Image missing alt text — hurts accessibility and shows broken icon when images are blocked",
          "line": 12,
          "column": 5,
          "element": "<img src=\"photo.jpg\" width=\"200\">",
          "fix": "Add an alt attribute. Use alt=\"\" for a decorative image."
        }
      ],
      "components": [
        { "tag": "container", "count": 1, "html_element": false },
        { "tag": "button", "count": 2, "html_element": true }
      ]
    }
  ],
  "summary": {
    "files": 1,
    "errors": 0,
    "warnings": 1
  }
}
```

`line`, `column`, `element` and `fix` are left out when they are not known: a finding about the whole email has no position.

`components` lists the components the template uses, in the order they first appear. `html_element` is `true` for a tag that is also standard HTML (`<button>`, `<menu>`, `<center>`, `<video>`, `<blockquote>`), which Inky replaced with its own markup.

For `build --json`, each file entry also includes an `html` field with the transformed output.

`inky rules --json` and `inky components --json` give the rules and the component reference in the same way.

## Editor Completion

Inky knows every tag, every attribute and the words an attribute takes. It writes that list in the two formats editors read, from the same registry the renderer and the validator use. The editor then offers `<callout>` and its `color`, with `primary`, `secondary`, `success`, `warning` and `alert`, and shows the description and an example when you point at a tag.

**VS Code, Cursor and Windsurf** read a custom-data file. Write it once, and again after you update Inky:

```bash
mkdir -p .vscode
inky components --format html-data > .vscode/inky.html-data.json
```

Then two settings, in `.vscode/settings.json`. The second one is for templates that end in `.inky`: the editor reads them as HTML.

```json
{
  "html.customData": ["./.vscode/inky.html-data.json"],
  "files.associations": { "*.inky": "html" }
}
```

**PhpStorm and WebStorm** read web-types. Write the file and name it in the `package.json` of the project:

```bash
inky components --format web-types > inky.web-types.json
```

```json
{ "web-types": "./inky.web-types.json" }
```

The npm package `@foundation/inky` ships both files. With it installed, PhpStorm and WebStorm find the web-types on their own, and VS Code takes `./node_modules/@foundation/inky/inky.html-data.json` in `html.customData`.

Five tags of Inky are also HTML tags (`<button>`, `<menu>`, `<center>`, `<video>`, `<blockquote>`). On these the editor offers the attributes of Inky beside the attributes of HTML. Completion is a help while you type; `inky validate` is the check.

## Configuration File

Place `inky.config.json` in your project root:

```json
{
  "src": "src/emails",
  "dist": "dist",
  "columns": 12,
  "data": "data.json",
  "hybrid": false,
  "plain_text": false,
  "bulletproof_buttons": false,
  "inline_css": true,
  "framework_css": "full",
  "variables": { "primary-color": "#ff6600" },
  "fragment": false,
  "disable_rules": ["spam-missing-unsubscribe"]
}
```

Optional fields:
- `data` — path to a JSON file or a directory. A file merges the same data into every template; a directory auto-pairs `data/welcome.json` with `src/welcome.inky` (per-template data). See [Data Merging](data-merging.md).
- `hybrid` — use hybrid `<div>` + MSO ghost table output (see [Hybrid Output](hybrid-output.md))
- `plain_text` — generate `.txt` plain text version alongside each HTML file
- `bulletproof_buttons` — generate VML bulletproof buttons for Outlook on all `<button>` components
- `inline_css` — `false` leaves the CSS in its `<style>` blocks (the same as `--no-inline-css`)
- `framework_css` — `"full"` (default), `"components"` (the grid and the components, no page or typography rules) or `"none"`. See [Component styles only](styles.md#component-styles-only)
- `variables` — theme variables for the stylesheet, as plain values. See [Variables without a stylesheet](styles.md#variables-without-a-stylesheet)
- `fragment` — `true` when the templates are parts of an email: the output has no `<html>`, `<head>` or `<body>`, and the rules for a whole email are skipped
- `disable_rules` — validation rules to turn off, by id (`inky rules` lists them)
- `trim_css` — `true` leaves out the rules of the stylesheet for classes that the email does not use
- `separate_css` — `true` writes the CSS that cannot be inlined to a `.css` file beside each HTML file, not into the HTML. See [The CSS that is left over](styles.md#the-css-that-is-left-over)

With this in place, just run `inky build` or `inky watch` with no arguments.

CLI flags always override config file values. A value of the wrong kind, such as `"columns": "twelve"`, stops the command with an error that names the key. A key that is not an option gives a warning that names it, with the nearest option when there is one.
