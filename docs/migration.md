---
raw: true
title: "Migration Guide: v1 to v2"
description: "Migrate from Foundation for Emails (Inky v1) to Inky v2. Covers syntax changes, removed features, and upgrade steps."
nav_group: "Guides"
nav_order: 3
---

# Migration Guide: v1 to v2

## Why Migrate

Inky v2 is a ground-up rewrite in Rust with significant improvements:

- **10-100x faster** -- Rust core compiles to native binary, WASM, or shared library
- **Cleaner syntax** -- attributes over classes, singular `<column>`, `sm`/`lg` shorthand
- **New components** -- page, video, hero, social, card, alert, badge, code-box, data-table, accordion, blockquote, preheader
- **CLI toolchain** -- `inky build`, `inky watch`, `inky validate`, `inky init`
- **CSS inlining** -- built-in, enabled by default
- **Framework CSS** -- SCSS framework with variable overrides, injected automatically
- **Layouts and includes** -- `<layout>`, `<include>`, template variables
- **Validation** -- catches missing alt text, Gmail clipping, Outlook issues
- **Template-friendly** -- auto-detects Handlebars, ERB, Jinja2, Mailchimp, etc.
- **Cross-platform** -- one engine powers CLI, Node.js, PHP, Python, and Ruby

## Running the Migrator

### Preview changes (stdout)

```bash
inky migrate email.inky
```

### Migrate a directory

```bash
inky migrate src/ -o migrated/
```

### Rewrite files in-place

```bash
inky migrate src/ --in-place
```

### Programmatic migration (any language)

```js
const inky = require("@foundation/inky");
const result = inky.migrateWithDetails(v1Html);
console.log(result.html);      // migrated HTML
console.log(result.changes);   // ["<columns> -> <column>", ...]
```

## Complete Migration Table

| v1 Syntax | v2 Syntax | Notes |
|-----------|-----------|-------|
| `<columns>` | `<column>` | Plural to singular |
| `</columns>` | `</column>` | Closing tag too |
| `<h-line>` | `<divider>` | Renamed |
| `$hr-border` | `$divider-border` | The variables `$hr-width`, `$hr-border`, `$hr-margin` and `$hr-align` are gone. The space around the line is the `spacing` attribute |
| `<hr>` | `<divider>` | No change needed: a plain `<hr>` is built as a divider, with 20px of space above and below. Wrap it in `<raw>` to keep a plain one |
| `<table class="body">…<center>` | `<page>` | Optional: the hand-written page table still works |
| `large="6"` on `<column>` | `lg="6"` | Shorthand |
| `small="12"` on `<column>` | `sm="12"` | Shorthand |
| `<spacer size="16">` | `<spacer height="16">` | Clearer attribute name |
| `<spacer size-sm="10">` | `<spacer sm="10">` | Shorthand |
| `<spacer size-lg="20">` | `<spacer lg="20">` | Shorthand |
| `<button class="small">` | `<button size="sm">` | Class to attribute, with the size of today |
| `<button class="alert">` | `<button color="alert">` | Class to attribute |
| `<button class="expand">` | `<button expand>` | Class to bare attribute |
| `<button class="radius">` | `<button>` and `$button-radius` | The class is taken off: see [Button corners](#button-corners) |
| `<button class="rounded">` | `<button>` and `$button-radius` | The class is taken off: see [Button corners](#button-corners) |
| `<button class="hollow">` | `<button hollow>` | Class to bare attribute |
| `<callout class="primary">` | `<callout color="primary">` | Class to attribute |
| `<menu class="vertical">` | `<menu direction="vertical">` | Class to attribute |
| `<center><menu>...</menu></center>` | `<menu align="center">...</menu>` | Wrapping to attribute |

### Tags that v2 takes over

Two standard HTML tags were plain HTML in v1 and are components in v2:

| Tag | In v1 | In v2 |
|-----|-------|-------|
| `<blockquote>` | Passed through as written | The [blockquote component](components.md#blockquote): a table with a rule on its left |
| `<video>` | Passed through as written | The [video component](components.md#video): a poster image with a play link as fallback |

The migrator does not change these tags, because it cannot know which one you want. It prints a note for each one it finds, and `migrateWithDetails()` returns the notes in `notes`:

```
  note email.html <blockquote> is an Inky component in v2 (2 found): it is no longer plain HTML. Wrap it in <raw> to keep it as written.
```

To keep the plain tag, wrap it in `<raw>`:

```html
<raw><blockquote>Left as written.</blockquote></raw>
```

`inky components` marks every tag that is also standard HTML, and the JSON output of `inky build` and `inky validate` lists the components a template uses.

### Button size values

`xs`, `sm`, `md`, `lg`. `md` is the size of a button that names none.

| v1 class | v2 size |
|----------|---------|
| `tiny` | `xs` |
| `small` | `sm` |
| `large` | `lg` |

`size="tiny"`, `size="small"` and `size="large"` still work.

### Button/callout color values

`primary`, `secondary`, `success`, `warning`, `alert`

### Button boolean attributes

`expand`, `expanded`, `hollow`

### Button corners

In v1 the classes `radius` and `rounded` gave one button round corners. In v2 the corners are a setting of the theme: the variable `$button-radius` is the radius of every button, and its default is `0`, a square button.

`inky migrate` takes both classes off and says how many buttons had one. To get the corners back, set the variable in a `<style type="text/scss">` block or a linked `.scss` file:

```scss
$button-radius: 3px;    // what class="radius" gave
$button-radius: 500px;  // what class="rounded" gave: a pill
```

An email with both kinds of button has to choose one. A button that must differ can take a class of your own with its own CSS.

## Before/After Examples

### Basic layout

**v1:**

```html
<container>
  <row>
    <columns large="6" small="12">Left</columns>
    <columns large="6" small="12">Right</columns>
  </row>
</container>
```

**v2:**

```html
<container>
  <row>
    <column lg="6" sm="12">Left</column>
    <column lg="6" sm="12">Right</column>
  </row>
</container>
```

### Button with styles

**v1:**

```html
<button class="small alert expand" href="#">Click Me</button>
```

**v2:**

```html
<button size="sm" color="alert" expand href="#">Click Me</button>
```

### Mixed classes (custom classes preserved)

**v1:**

```html
<button class="small alert custom-btn" href="#">Click</button>
```

**v2:**

```html
<button class="custom-btn" size="sm" color="alert" href="#">Click</button>
```

Custom CSS classes that aren't migration targets are preserved in the `class` attribute.

### Full template

**v1:**

```html
<container>
  <row>
    <columns large="6" small="12">
      <button class="small alert" href="#">Click</button>
      <spacer size="16"></spacer>
      <h-line></h-line>
      <callout class="primary">Important</callout>
    </columns>
    <columns large="6" small="12">
      <center>
        <menu class="vertical">
          <item href="#">Link</item>
        </menu>
      </center>
    </columns>
  </row>
</container>
```

**v2:**

```html
<container>
  <row>
    <column lg="6" sm="12">
      <button size="sm" color="alert" href="#">Click</button>
      <spacer height="16"></spacer>
      <divider></divider>
      <callout color="primary">Important</callout>
    </column>
    <column lg="6" sm="12">
      <menu align="center" direction="vertical">
        <item href="#">Link</item>
      </menu>
    </column>
  </row>
</container>
```

## Breaking Changes

1. **v1 syntax isn't fully supported, but it doesn't hard-fail the build either.** A handful of common v1 patterns (`<columns>`, `<h-line>`, `large="..."`/`small="..."` on `<column>`, `size="..."`/`size-sm="..."`/`size-lg="..."` on `<spacer>`) are still accepted as compatibility aliases and just produce a `v1-syntax` warning from `inky build`/`inky validate`. Other v1 patterns — class-based styling like `<button class="small alert expand">`, `<center><menu>` wrapping — aren't recognized at all and are silently treated as plain CSS classes, with none of the v1 behavior and no warning. Run `inky migrate` first rather than relying on the aliases or the warning to catch everything.

2. **`.inky` file extension** -- Source templates should use `.inky`. The CLI auto-generates `.html` output files. Both `.inky` and `.html` are accepted as input.

3. **CSS inlining is on by default** -- v1 had no built-in inlining. If you handle inlining separately, pass `--no-inline-css`.

4. **Framework CSS is injected by default** -- The built-in SCSS framework is compiled and injected into each email. Disable with `--no-framework-css` if you use your own CSS.

5. **`<blockquote>` and `<video>` are components.** A v1 template that uses them as plain HTML gets Inky's markup in v2. See [Tags that v2 takes over](#tags-that-v2-takes-over).

6. **Merge data is escaped.** With `--data` (or `transformWithData` and the `data` build option), `{{ value }}` is escaped for HTML. The 2.0 betas before beta.12 inserted it as written. If a value is HTML you made yourself, write `{{ value | safe }}`. See [Escaping](data-merging.md#escaping).

7. **`role="presentation"` on all layout tables** -- v2 adds accessibility attributes to all generated tables. This is a non-breaking output change but may affect CSS selectors or snapshot tests.

8. **Text gets no hyphens.** The stylesheet of v1 set `hyphens: auto` on every cell, so an email with a `lang` attribute hyphenated its text. v2 does not. To get the hyphens back, add `td, th { hyphens: auto; -webkit-hyphens: auto; }` to the styles of the email.

## How the Migrator Works

`inky migrate` is a tag scanner, not a regex rewrite -- it parses each tag properly rather than pattern-matching across the raw string. That means:

- **Attributes are never dropped, reordered, or corrupted.** Attributes after `class="..."` on `<callout>`/`<menu>`, attribute values containing `/` or `>`, and attribute names/values that merely look like a migration target (e.g. a `data-large` attribute, or a value of `large=`) are all left alone -- only the documented class-to-attribute conversions happen.
- **Tag matching is case-insensitive.** `<COLUMNS>`, `<Columns>`, and `<columns>` all migrate the same way.
- **Formatting outside migrated tags is preserved byte-for-byte.** Only the tags actually being migrated are rewritten; everything else in the file -- whitespace, line breaks, quoting style -- is untouched.
- **v1 syntax inside HTML comments, `<raw>` blocks, `<script>`/`<style>`/`<textarea>`/`<title>` content, and ERB `<% %>` tags is left alone.** The scanner doesn't migrate text that isn't actually markup in that context.

## Tips

- Run `inky validate` after migration to catch any remaining issues.
- The migrator is safe to run multiple times -- already-migrated syntax is left unchanged.
- Use `inky migrate --in-place` with version control so you can review the diff.
- The `migrateWithDetails()` API returns a list of changes made, useful for logging or reports, and a list of notes for the things it left for you.
