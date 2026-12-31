---
raw: true
title: "Guide for AI Agents"
description: "Rules for an AI agent that writes or edits Inky templates: validate after every edit, look up components, tags that are also HTML, fragments, and untrusted values."
nav_group: "Guides"
nav_order: 6
---

# Inky for AI agents

Read this before you write or edit an Inky template. It applies to the `inky` command and to the Inky libraries for PHP, Node, Python and Ruby.

Inky turns short tags such as `<row>`, `<column>` and `<button>` into the table markup that email clients need. The output is long and easy to break by hand, so edit the template, never the output.

## Validate after every edit

Run the validator each time you change a template, and fix what it reports before you go on.

```bash
inky validate email.inky --json
```

Each finding has a `rule`, a `severity` (`error` or `warning`), a `message`, and where they are known the `line`, `column`, the `element` as written, and a `fix`. The command exits with 1 when there is an error. Warnings do not fail it unless you add `--strict`.

- `inky rules` lists every rule. `inky rules <id>` explains one.
- `--disable <id>` turns a rule off. Do this only when the rule does not apply, for example `spam-missing-unsubscribe` on a password reset email. Do not turn a rule off to make a finding go away.

From a library, call `validate`. It returns the same findings and takes the same options (`disable`, `fragment`).

## Look up a component, do not guess

```bash
inky components              # every tag, one line each
inky components blockquote   # attributes, defaults and an example
inky components --json       # the same list for a program
```

From a library, call `components()`. A tag or an attribute that is not in this list is not an Inky feature. Inky passes an unknown tag through unchanged and copies an unknown attribute to the output, where it does nothing. The validator reports them as `unknown-tag` and `unknown-attribute`, with the nearest name.

Options are attributes, not classes: `<button color="secondary" size="lg">`, `<callout color="success">`, `<column sm="12" lg="6">`.

An attribute that takes one of a few words has them in `values` of the list. Write one of them: the validator reports another word as `unknown-value`. The words are the same on every component, and the same as in Yeti, the Foundation framework for sites. A size is `xs`, `sm`, `md` or `lg`. A color of the theme is `primary`, `secondary`, `success`, `warning` or `alert`, and the `type` of an `<alert>` is `primary`, `success`, `warning` or `alert`. Write `alert`, not `danger` or `error`, and `primary`, not `info`.

A code that the reader types or copies (a one-time code, a license key, a coupon) goes in `<code-box>`, not in a `<callout>` or a `<code>` tag: the box has a monospace font and never breaks the code with a hyphen. Add `size="sm"` for a long value that the reader copies, such as a license key or a DNS record.

Rows of data (the lines of an order, a list of records) go in `<data-table>`, with the rows and cells as HTML: `<data-table><thead><tr><th>Item</th><th class="text-right">Price</th></tr></thead><tbody><tr><td>Widget</td><td class="text-right">$8.00</td></tr></tbody></data-table>`. Do not build them from `<row>` and `<column>`, which are for layout, and do not write a plain `<table>`, which has no look in an email. Add `striped` for a background on every second row.

## Tags that are also HTML

Inky takes over five standard HTML tags and replaces them with its own markup: `<button>`, `<menu>`, `<center>`, `<video>` and `<blockquote>`. A plain `<hr>` is built as a `<divider>`. A build result lists the components a template used, with `html_element: true` on these.

To keep one of them as plain HTML, wrap it in `<raw>`:

```html
<raw><blockquote>Left as written.</blockquote></raw>
```

Inky leaves everything inside `<raw>` alone. Use it also for markup from a merge tag system that Inky must not parse.

## Tags that exist only in v2

These tags are not in Inky v1 (the `inky` package on npm, versions 1.x): `<divider>`, `<image>`, `<video>`, `<hero>`, `<social>`, `<social-link>`, `<card>`, `<alert>`, `<badge>`, `<code-box>`, `<data-table>`, `<accordion>`, `<accordion-item>`, `<blockquote>`, `<outlook>`, `<not-outlook>`, `<preheader>` and `<page>`. Check which version a project uses before you write them. In the components list they have `since: "v2"`.

v1 names still work in v2: `<columns>` for `<column>` and `<h-line>` for `<divider>`. `<preview>` is another name for `<preheader>`. `inky migrate` rewrites v1 templates.

## A whole email or a part of one

Say which one you are building. The two are different.

A whole email has a `<container>`, a preheader and an unsubscribe link, and the result is a full page with `<html>` and `<body>`. Put everything in the `<body>` but the `<preheader>` inside one `<page>`: it is the table around the email, so you write no `<table class="body">` by hand. A page with a layout table of its own, where Inky tags sit in the HTML of a host, needs no `<container>`.

A fragment is a part of an email that another system wraps, such as the body of a message that a CMS puts in its own layout. Build and validate it as a fragment:

```bash
inky build part.inky --fragment --components-css
inky validate part.inky --fragment
```

- `--fragment` (library option `fragment`) gives output with no `<html>`, `<head>` or `<body>`, and skips the rules that only make sense for a whole email.
- `--components-css` (library option `framework_css: "components"`) uses the styles of the grid and the components only. It leaves out the typography and page styles, so plain text keeps the look of the email around it. A table or an image that you write yourself keeps that look too: the styles of the components do not reach it.
- A build option that Inky does not know is a warning in the result, not an error: read `warnings` after a build.
- For a part that a host puts in its own page: `separate_css` gives the CSS that cannot be inlined in the `css` field of the result (`--separate-css` writes a `.css` file), and `trim_css` (`--trim-css`) keeps only the rules for the classes in use. `"variables": {"dark-mode": "false"}` leaves the dark mode rules out.

## Values that come from people

Treat a name, a title, a URL or any other value from a user or a database as untrusted.

- Merge data is escaped for HTML: `{{ name }}` is safe in text and in attributes. Do not add `| safe` to a value from a person. Use `| safe` only for HTML your own code made.
- If you build the template as a string in code, escape each value for HTML before you put it in.
- Inky escapes the attribute values it copies into its own markup (`href`, `src`, `alt`, colors and sizes), so a value cannot break out of an attribute there. It does not check where a link goes. Only allow `http:`, `https:` and `mailto:` addresses from users.
- Theme variables (`--var name=value`, library option `variables`) take plain values such as a color or a size. Inky refuses a value that is not plain, and a name the stylesheet does not have.

## Theme

Change the look with variables, not with new CSS:

```bash
inky build email.inky --var primary-color=#F97318 --var global-radius=6px
```

A `<style type="text/scss">` block in the template or in its layout sets variables too (`$primary-color: #F97318;`), and it works the same in the CLI and in every library. A later block wins over an earlier one, and a block wins over `--var` and the `variables` option. In a project, put overrides in the theme stylesheet or under `variables` in `inky.config.json`. `inky variables` lists every variable with its default (library function `variables()`).

Round corners of a button are a theme variable, not an attribute: `$button-radius: 4px` rounds every button of the email, and `500px` gives a pill. A button has no `radius` or `rounded` flag. Only a bulletproof button takes `radius="8"`, in pixels, for Outlook for Windows.

When the Sass has an error, the build fails and names the line as you wrote it ("line 3 of the SCSS block"). `@warn` and `@debug` in the Sass are warnings of the build.

A color attribute of a component (`color`, `text-color`, `bg-color`, `background`) takes a CSS color such as `#1a73b5`, not a name such as `success`. The names are for `<callout color="success">`, `<button color="alert">` and `<alert type="warning">`.

## CSS and HTML of your own

An email is not a web page. Most email clients do not support the CSS of a web layout, and some remove what they do not know.

- Lay content out with `<row>` and `<column>`, not with flexbox or grid. Make vertical space with `<spacer>`, not with `gap` or a margin.
- Write plain values: a size in `px`, a color as `#rrggbb` or `rgb(0, 128, 0)` with commas. Do not use `var()`, `calc()`, `clamp()`, `rem`, `oklch()` or `rgb(0 128 0)` without commas. Gmail removes the whole `style` attribute that has a color in a form it does not know.
- Use JPEG, PNG or GIF images. Do not use `<picture>`, an inline `<svg>`, `<form>`, a WebP or AVIF image, or an image as base64.

The validator reports these as `unsupported-css` and `unsupported-html`, and each finding names the email clients that fail. Content inside `<not-outlook>` does not reach Outlook for Windows, so a feature that only Outlook for Windows fails is fine there.

## Preheader

Put the inbox preview text in `<preheader>`. It can be anywhere in the template: Inky moves it to the start of the body and hides it. It holds plain text, and only the first one is used.

## More

The guides are in the `docs` folder of the Inky repository, https://github.com/foundation/inky:

- Components: `docs/components.md`, or `inky components`
- Styles and variables: `docs/styles.md`, or `inky variables`
- Data merging: `docs/data-merging.md`
- Library functions: `docs/bindings.md`
- Moving from v1: `docs/migration.md`

The site is https://www.foundationcss.com/inky.
