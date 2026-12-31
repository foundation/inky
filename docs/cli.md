---
raw: true
title: "Inky on the Command Line"
description: "How to use the inky command on its own: start a project, preview your emails live, build them with data, check them before you send, and call Inky from a script or from any language."
nav_group: "How To"
nav_order: 1
---

# Inky on the Command Line

The `inky` command is one program with no runtime to install. It does all that the Inky libraries do, and it adds a project scaffold, a live preview and a file watcher.

You can use it in three ways:

- **Alone.** Write your emails as Inky files, build them, and paste or upload the HTML to the service that sends them.
- **Beside an app.** Your app builds its emails with an Inky library, and you use the command for the preview and for the checks in CI. Both read the same files and give the same HTML.
- **From a script, or from a language that has no Inky library.** Pipe a template in and get the email out.

This page goes through the work in order. For every flag of every command, see [CLI Commands](getting-started.md#cli-commands).

## Install

With Homebrew, on macOS or Linux:

```bash
brew install foundation/inky/inky
```

Or download the program for your system from the [GitHub releases](https://github.com/foundation/inky/releases) and put it on your `PATH`. [Installation](getting-started.md#installation) has the file for each system, and the Cargo command.

Check it:

```bash
inky --version
```

## Start a project

```bash
inky init emails
cd emails
```

This makes a folder with a starter email and all that it needs:

```
emails/
├── inky.config.json          where the files are, and the options of the build
├── data/
│   └── welcome.json          sample data for welcome.inky
└── src/
    ├── emails/
    │   └── welcome.inky      one file for each email
    ├── layouts/
    │   └── default.html      the page around every email
    ├── partials/
    │   ├── header.inky
    │   └── footer.inky
    ├── components/
    │   └── cta.inky          a tag of your own: <ink-cta>
    └── styles/
        └── theme.scss        the look of every email
```

An email names its layout in its first line and then has only its own content:

```html
<layout src="../layouts/default.html" title="Welcome!" preheader="Thanks for signing up.">
<container>
  <row>
    <column>
      <h1>Welcome, {{ user_name }}!</h1>
      <button href="{{ cta_url }}">Get Started</button>
    </column>
  </row>
</container>
```

To add an email, add a file to `src/emails`. [Layouts and Includes](getting-started.md#layouts-and-includes) explains the layout, the partials and the tags of your own.

## See your emails while you write

```bash
inky serve
```

Open `http://127.0.0.1:3000`. The page lists your emails. Open one, edit its file, and the browser shows the new build when you save. A change to the layout, a partial, the theme or the sample data builds every email again.

The preview fills the `{{ ... }}` tags from the sample data: `data/welcome.json` goes with `welcome.inky`. Keep one sample file for each email.

Two options that help:

```bash
inky serve --port 8080          # another port
inky serve --host 0.0.0.0       # open to your network, to look at an email on your phone
```

The server is open only to your own machine unless you pass `--host`.

## Build

```bash
inky build
```

```
  built src/emails/welcome.inky → dist/welcome.html

done Transformed 1 file(s)
```

`build` reads the layout and the partials, fills in the data, compiles the theme, turns the Inky tags into tables and writes the styles onto the tags. Each file in `dist` is a whole email, ready to send.

The common options:

```bash
inky build --data data          # fill the tags from the sample data
inky build --plain-text         # also write welcome.txt, the plain text part
inky build --strict             # exit with 1 when the validator finds something
inky watch                      # build again each time a file changes
```

To build one file, name it and say where the result goes:

```bash
inky build src/emails/welcome.inky --data data/welcome.json -o welcome.html
```

Without `--data`, the `{{ ... }}` tags stay in the HTML as text. That is what you want when the service that sends the email fills them in, for example a mailing platform with its own merge tags. Inky leaves the tags of the common template languages alone (see [Template-Friendly](getting-started.md#template-friendly)).

## Set the options once

`inky.config.json` holds what you would type each time. With it, `inky build`, `inky watch` and `inky serve` need no arguments.

```json
{
  "src": "src/emails",
  "dist": "dist",
  "components": "src/components",
  "data": "data",
  "plain_text": true,
  "variables": { "primary-color": "#6f4e37" }
}
```

A flag on the command line wins over the file. [Configuration File](getting-started.md#configuration-file) lists every key.

## Change the look

The look of every email is in `src/styles/theme.scss`. Each line sets one variable of Inky's stylesheet:

```scss
$primary-color: #6f4e37;
$body-font-family: Georgia, 'Times New Roman', serif;
$button-radius: 6px;
```

The buttons, links, callouts and every other component follow these values, so you write no CSS for them.

To see which variables there are:

```bash
inky variables                  # every variable with its default
inky variables primary-color    # one variable
```

To set a variable for one build, with no change to a file:

```bash
inky build --var primary-color=#F97318 --var button-radius=20px
```

A value that `theme.scss` sets wins over `--var`. Use `--var` for a variable that the theme file leaves alone, or mark the value in the file as a default: `$primary-color: #6f4e37 !default;`.

A wrong name stops the build and names the right one:

```
error: SCSS compilation failed: The stylesheet has no variable 'primary-colour'. Did you mean 'primary-color'?
```

[Style Reference](styles.md) has every variable.

## Check before you send

```bash
inky validate src/emails
```

The validator reads your templates and reports what will go wrong in a mail client. Each finding has the file, the line and the column, the rule, and how to fix it:

```
  error src/emails/sale.inky:6:7 [button-no-href] Button #1 missing href attribute: "Shop the sale"
       fix: Add an href attribute to the button.
  warn src/emails/sale.inky:5:7 [missing-alt] Image missing alt text — hurts accessibility and shows broken icon when images are blocked
       fix: Add an alt attribute. Use alt="" for a decorative image.
  ok src/emails/welcome.inky

  Validated 2 file(s)
```

It checks for missing `alt` text and links, CSS and HTML that mail clients do not support, low contrast, an email that Gmail would cut off, and more. It knows your layout, so a finding in the footer is reported for each email that uses it.

Always name the folder or the file. With no path, `validate` reads a template from standard input.

**Explain a rule, or turn it off.**

```bash
inky rules                              # every rule
inky rules button-no-href               # one rule, with the fix
inky validate src/emails --disable spam-missing-unsubscribe
```

Turn a rule off only when it does not apply, such as the unsubscribe rule for a password reset email.

**Check for spam triggers.** Run this on the built emails:

```bash
inky spam-check dist
```

It looks for text in capitals, rows of exclamation marks, too many images for the text, a missing unsubscribe link and phrases that spam filters know.

### Exit codes

A command exits with 1 in these cases, and with 0 in all others:

- `inky validate`: there is an error.
- `inky validate --strict`: there is an error or a warning.
- `inky build`: the build fails.
- `inky build --strict`: the build fails, or the validator finds an error or a warning.
- `inky spam-check`: there is a finding.

So one line stops a CI pipeline before a broken email ships:

```bash
inky validate src/emails --strict && inky build
```

## Look things up

The command has the reference built in, for the version you have installed:

```bash
inky components                 # every tag, one line each
inky components button          # the attributes of one tag, with an example
inky rules                      # every validation rule
inky variables                  # every variable of the theme
```

```
<button> (also an HTML tag: wrap a plain one in <raw>)
  A link that looks like a button. It needs an href.
  href  The address the button opens.
  target  The link target, such as _blank.
  size [default: md]  The size of the button.
    xs | sm | md | lg
  color  A color of the theme. Without it the button is primary.
    primary | secondary | success | warning | alert
  ...

    <button href="https://example.com" size="lg">View your order</button>
```

Your editor can show the same reference while you type. `inky components` writes the list in the two formats that editors read:

```bash
inky components --format html-data > .vscode/inky.html-data.json   # VS Code, Cursor, Windsurf
inky components --format web-types > inky.web-types.json           # PhpStorm, WebStorm
```

The editor then completes the tags, the attributes and the words an attribute takes. [Editor Completion](getting-started.md#editor-completion) has the settings that point the editor at the file.

## Outlook

Outlook for Windows shows an email in its own way. Two flags are for it:

```bash
inky build --bulletproof-buttons    # add VML to each button, so that Outlook shows its shape and color
inky build --hybrid                 # divs for modern clients, with tables for Outlook only
```

[Hybrid Output Mode](hybrid-output.md) says when to use `--hybrid`. [Email Client Compatibility](compatibility.md) says what works where.

## Build a part of an email

Sometimes another system has the layout, and Inky makes only a block that goes into it: the body of a message in a CMS, or one section of a newsletter. Build a fragment:

```bash
inky build part.inky --fragment --components-css --separate-css --trim-css -o part.html
```

- `--fragment`: the result has no `<html>`, `<head>` or `<body>`.
- `--components-css`: the styles of the grid and the components only, so the text around your part keeps its look.
- `--separate-css`: the CSS that cannot be written onto the tags, such as the rules for small screens and dark mode, goes to `part.css`. Put it in the `<head>` of the page that wraps the part.
- `--trim-css`: only the rules for what the part uses.

A callout and a button built this way are about 3 KB of HTML and 1.5 KB of CSS.

Check a part with `inky validate part.inky --fragment`, which leaves out the rules for a whole email.

## Use it from a script

`build`, `validate` and `spam-check` read a template from standard input when you give no file. `build` then writes the email to standard output:

```bash
echo '<button href="https://example.com">Go</button>' | inky build --fragment --no-framework-css
```

```html
<table class="button" role="presentation" cellpadding="0" cellspacing="0">
<tbody>
<tr>
<td>
<table role="presentation" cellpadding="0" cellspacing="0">
<tbody>
<tr>
<td><a href="https://example.com">Go</a>
</td></tr></tbody></table></td></tr></tbody>
</table>
```

In a project folder, name the file. There, `inky build` with no path builds the project and does not read the pipe.

`--json` gives a result that a program can read. `build`, `validate`, `spam-check`, `components`, `rules` and `variables` have it.

```bash
echo '<button>Go</button>' | inky validate --fragment --json
```

```json
{
  "files": [
    {
      "path": "stdin",
      "diagnostics": [
        {
          "severity": "error",
          "rule": "button-no-href",
          "message": "Button #1 missing href attribute: \"Go\"",
          "line": 1,
          "column": 1,
          "element": "<button>",
          "fix": "Add an href attribute to the button."
        }
      ],
      "components": [
        { "tag": "button", "count": 1, "html_element": true }
      ]
    }
  ],
  "summary": { "files": 1, "errors": 1, "warnings": 0 }
}
```

`inky build --json` has the same shape, and each file also has an `html` field with the built email. [JSON Output](getting-started.md#json-output) describes the fields.

An AI agent that writes templates can use the same commands: `inky components --json` for the facts and `inky validate --json` after each edit. See the [guide for AI agents](agents.md).

## Use it from a language that has no library

Inky has libraries for [Node.js](node.md), [PHP](php.md), [Python](python.md), [Ruby](ruby.md) and [Go](go.md). In any other language, run the command as a child process:

1. Write the data for the email to a JSON file.
2. Run `inky build` with the template, the data file and the place for the result.
3. Check the exit code, and read the two files.

```bash
inky build src/emails/receipt.inky --data /tmp/receipt-4821.json --plain-text -o /tmp/receipt-4821.html
```

The exit code is 0 when the email was built, and 1 when it was not, with the reason on standard error. `receipt-4821.html` and `receipt-4821.txt` are the two parts to send.

One run takes about 10 milliseconds, so a process for each email is fine for most apps.

## Move from Inky v1

```bash
inky migrate old.inky
```

```
  migrated old.inky <columns> → <column>
  migrated old.inky <column> attribute large → lg
  migrated old.inky <column> attribute small → sm
<column lg="6" sm="12">Hi</column>
```

`migrate` prints the new template and says what it changed. `inky migrate src/ --in-place` rewrites a folder. The [Migration Guide](migration.md) has the details.

## Where to go next

- [CLI Commands](getting-started.md#cli-commands): every flag of every command
- [Component Reference](components.md): every tag with its attributes
- [Style Reference](styles.md): every variable of the theme
- [Data Merging](data-merging.md): the template syntax
- The pages for [Node.js](node.md), [PHP](php.md), [Python](python.md), [Ruby](ruby.md) and [Go](go.md): how to build the same files from your app
