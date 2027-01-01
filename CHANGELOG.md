# Changelog

All notable changes to the Inky project will be documented in this file.

## 2.0.0-beta.16

### Added

- **Six example emails** in `examples/emails`: welcome, receipt, newsletter, event invitation, password reset and service notice of one brand. They are one Inky project, with one layout, one theme and a data file for each email, and a test builds them on every change.

### Fixed

- **A link to a web font no longer stops the build.** A `<link rel="stylesheet">` that points at another server, such as a Google Fonts link, made the build fail with "Loading external URLs requires the `http` feature". The link now stays in the `<head>` as written: its rules cannot be inlined, and a mail app that reads the link loads the font itself.
- **A short email has no light strip under it in dark mode.** The page styles give `html` the page color, and only `body` went dark. `html` now takes `$dark-body-background` too.

## 2.0.0-beta.15

### Added

- **The catalog lists the words an attribute takes.** An attribute that takes one of a few words, such as the `size` of a button, has them in `values`: `inky components --json` and `components()` in every package give `"values": ["xs", "sm", "md", "lg"]`, and `inky components button` prints them under the attribute. Before, the words were only in the text of the description. The attributes with a list are `size` and `color` of `<button>`, `color` of `<callout>`, `type` of `<alert>`, `size`, `color` and `align` of `<code-box>`, `direction` of `<menu>` and `align` of `<social>`.
- **The Go package has what an attribute takes.** `ComponentAttribute` in `inky-go` had the name and the description only. It now has `Default`, `Values` and `Value` (`"color"` for an attribute that takes a CSS color), as the other packages do. The TypeScript types of the Node.js package have `value` too.
- **Validation rule `unknown-value`**: a word that an attribute does not take, such as `<button size="huge">` or `<callout color="info">`. The component writes a class for the word that the stylesheet does not have, so the email was built without that look and with no word about the mistake. The fix names the nearest word (`Did you mean "success"?`), answers `danger`, `error` and `info` with the color of the theme they mean, and lists the words the attribute takes. A value that a template tag fills in is not judged. If you use such an attribute to put a class of your own on a component, write the class in `class`, or turn the rule off.

- **Completion in the editor.** `inky components --format html-data` writes the custom data that VS Code, Cursor and Windsurf read, and `inky components --format web-types` writes the web-types of PhpStorm and WebStorm: every tag with its description and example, every attribute with its default, and the words an attribute takes. The npm package ships both files (`inky.html-data.json`, `inky.web-types.json`), and the JetBrains editors find theirs on their own. `docs/getting-started.md` has the two settings for VS Code.
- **`valign` of a `<column>` is in the catalog**, with `top`, `middle` and `bottom`. The attribute worked before, because a column keeps the attributes it does not read; now `inky components column` lists it and `unknown-value` reports another word.

### Changed

- **Breaking with `--strict`: a word that an attribute does not take stops the build.** The new rule `unknown-value` gives a warning, and `inky build --strict` and `inky validate --strict` exit with an error on a warning. Two kinds of template get one that built clean before: a template with a word of its own in `size`, `color`, `type`, `direction` or `align`, such as `<button color="brand">`, and a template with a `valign` on a `<column>` that is not `top`, `middle` or `bottom`. The output of both is the same as before. Write a class of your own in `class`, or turn the rule off with `--disable unknown-value` or `disable_rules` in `inky.config.json`. Without `--strict` the build goes on and prints the warning.
- **Breaking for the Rust crate: an `AttributeInfo` cannot be made outside `inky-core`.** The struct has two more public fields, `values` and `older_values`, and two that are private, so a struct literal in your own code does not compile. Code that reads the catalog (`catalog::components`) is the same, and so is its JSON apart from the new `values`. The packages for Node.js, PHP, Python, Ruby and Go are not affected.
- **The attribute tables of the component reference are written from the registry**, the list that the renderer and the validator read. `bin/sync-docs.sh` writes them and `cargo test` fails when one is stale. The descriptions of the catalog got the details that only the tables had (the `collapse` class of a row, the `dotted` and `dashed` classes of a divider), and code in a description is now between backticks. `inky components <tag>` shows the text without them.
- **Sizes and colors have the words of Yeti**, the Foundation framework for sites, so that a size or a color is written the same way in an email and on a page.
  - The size of a `<button>` is `xs`, `sm`, `md` or `lg`. `md` is the size of a button that names none. `tiny`, `small` and `large` still work, with no warning.
  - `<code-box size="sm">` is the small code box. `size="small"` still works.
  - The `type` of an `<alert>` is a color of the theme: `primary`, `success`, `warning` or `alert`. `info` and `error` still work, as `primary` and `alert`. The classes of the output (`alert-info`, `alert-error`) and the variables `$alert-box-info` and `$alert-box-error` keep their names.
  - The output of a template does not change: the classes of the stylesheet (`tiny`, `small`, `large`) are the same.
  - `inky migrate` writes `size="sm"` for the v1 class `small`, `size="xs"` for `tiny` and `size="lg"` for `large`. The layout of `inky init` and the documentation use the new words.
- **Breaking: the five colors of the theme are the default colors of Yeti.** An email built with the defaults looks different: `$primary-color` is `#006bbb` (was `#1a73b5`), `$secondary-color` is `#7750b1`, a violet (was the gray `#777777`), `$success-color` is `#1b7e2a` (was `#3adb76`), `$warning-color` is `#955b00` (was `#ffae00`) and `$alert-color` is `#af3c3a` (was `#ec5840`). White text on each has a contrast of 4.5:1 or more. Before, the text of a secondary, success, warning and alert button failed the rule `low-contrast` of Inky itself, at 4.4:1, 1.8:1, 1.8:1 and 3.4:1. An email that sets these variables is built as before. To keep the old colors, set the five variables to the old values; `docs/styles.md` has the lines.
  - The default `bg-color` of a bulletproof button is `#006bbb`.
  - The border of a callout with a color is the color itself (`$callout-border-primary` and the four others). It was the color made 20% darker, which is close to black for a dark color.
  - In dark mode a callout, an alert and a code box with a color get the color mixed into `$dark-container-background`. They got the color made 30% darker, which is black for a dark color.
  - A secondary button gets darker when the pointer is on it, as the other buttons do (`$button-secondary-background-hover`). It got lighter.

### Fixed

- **`npm install @foundation/inky` installs the newest beta.** The npm tag `latest` stayed on the first version of the package, `2.0.0-beta.11`, so an install without `@beta` got that one. A release now moves `latest` with each beta, until there is a stable version to keep it.
- **A long word does not make the email wider.** A long address, a license key or a long name in the text made the whole email as wide as the word, so a phone showed it with a sideways scroll: a cell of a table grows to hold its longest word. The cell of a container now has `word-break: break-word`, and what is in the container inherits it, so the word breaks, in a paragraph and in a heading, on every screen. The note of 2.0.0-beta.14 that such a word breaks through `word-wrap: break-word` was wrong: that property breaks a word only in a cell that cannot grow.
  - Words stay whole where cells share the width: in a `<data-table>`, a `<menu>`, the `<social>` links and columns that sit side by side (`word-break: normal`). A cell that may break anywhere breaks plain words such as "Amount" to make room for its neighbor. A long value in one of these still widens the email: put it in a `<code-box>` or in a column of its own.
  - A column that is narrower than the row on a large screen and stacks on a small one breaks a long word on the small screen only.
  - An email with plain words is laid out as before, on every screen.
  - Yahoo Mail and AOL take `word-break` out of an email, so they show a long word as before.
- **Breaking: the `width` attribute of an `<img>` is its width in every mail client.** The stylesheet gave every image `width: auto`, and a width in the stylesheet wins over the attribute. So `<img width="36">` on a file of 72 pixels was 36 pixels wide in Outlook for Windows, which reads the attribute, and 72 everywhere else, and the rule `img-no-width` asked for an attribute that only Outlook followed. The stylesheet no longer sets a width. An `<image>` was right already: it writes its width as a style.
  - An `<img>` with a `width` that is not the width of its file changes size outside Outlook. To keep the size of the file, take the attribute off, or write `style="width: auto"` on the image.
  - An icon of a `<social-link>` is 24 pixels wide in every client, and the image of a `<card>` has the width of the card.
  - On a small screen an image keeps its `width` too, and is narrower where the column is (`max-width: 100%`). Before, it got the width of its file there.
- **Plain text has no stray spaces, and a block is a line of its own.** The text of `--plain-text`, `plain_text` and `toPlainText()` began with a space and had spaces at the ends of lines, lines of spaces alone, and the padding of the preheader as a run of spaces. Two cells of a table were one line, so the text after a preheader, an image, a quote or a button followed it on the same line.
  - The content of a cell or a `<div>` starts on a line of its own. The preheader has an empty line after it.
  - A `<blockquote>` of Inky is a quote, with `> ` before each line. It was plain text, because the component is a table.
  - A button has an empty line before and after it.
  - `&nbsp;` is a space, and a cell with nothing but spaces, such as a `<spacer>`, is no line.
- **`transparent` is written as `transparent`.** The Sass compiler wrote it as `rgba(0,0,0,0)`: with `$container-background: transparent` on every container, and in the rules for a striped data table in dark mode. Outlook for Windows does not read `rgba()`.

## 2.0.0-beta.14

### Added

- **New component `<page>`: the table around the whole email.** Every layout wrote `<table class="body"><tr><td class="center" align="center" valign="top"><center>` by hand. `<page>` writes it: a table as wide as the window with the background of the page and the content in the center. Write it once in the `<body>`, around everything but the `<preheader>`. The content is centered as inside `<center>`, so a build with `<page>` is the same as with the hand-written table. The layout of `inky init` uses it. A layout that has the table by hand needs no change.
- **New component `<data-table>`: a table that is a table**, such as the lines of an order or a list of records. Write the rows and cells as HTML inside it: `<data-table><thead><tr><th>Item</th><th>Price</th></tr></thead><tbody><tr><td>Widget</td><td>$8.00</td></tr></tbody></data-table>`. Before, a plain `<table>` in an email lost its look to the resets that Inky needs for its layout tables: no padding, no lines, no bold header. The component gives the cells padding, a line under each row and a header row with a background, and `striped` gives every second row a background. The look comes from the `$data-table-*` variables, and dark mode has its own colors. The table has no `role="presentation"`, so a screen reader reads it as a table. `text-right` and `text-center` on a cell align a column of numbers. The plain text version has one line for each row.
- **New component `<code-box>`: a box for a code that the reader types or copies**, such as a one-time code, a license key or a coupon. `<code-box>482 913</code-box>` shows the code in a monospace font with space between its characters, on a light tint of the primary color. A code that is too long for its line breaks after a hyphen of its own, or inside a group of characters when there is no other place, and never gets a hyphen that is not in the code. `size="small"` is the look for a long value that the reader copies, such as a license key or a DNS record. `align` is `center` (the default), `left` or `right`. `color` is a color of the theme, as on `<callout>`. `spacing` is the space below the box in pixels. The look is in the `$code-box-*` variables, and the box has dark mode rules.
- **A misspelled variable in a `<style type="text/scss">` block is a build warning.** `$buton-radius: 9px;` made a new variable that nothing reads, so the button kept its radius and the build said nothing. The `variables` option refused the same name. The build now has a warning for a variable that the template's SCSS sets at its top level, that the stylesheet does not have and that the SCSS does not read: `The stylesheet has no variable 'buton-radius'. Did you mean 'button-radius'?`. It is in `warnings` of a build in every package, and the CLI prints it. A variable that you define and use in your own Sass has no warning.
- **Stylesheet variable `$callout-radius`**: round corners for a `<callout>`. The default is `0`, a square callout, as before.
- **Validation rule `unknown-attribute`**: an attribute on a component that the component does not read, such as `<button colr="alert">` or `<column offset="2">`. A component copies such an attribute to its output, where it does nothing, so the email was built with no word about the mistake. The fix names the nearest attribute (`Did you mean "color"?`), says that an offset is a class, or lists the attributes that the component reads. HTML attributes such as `id`, `style`, `align` and `width`, `data-*` and `aria-*` attributes, and the attributes of a script framework (`:class`, `@click`, `x-show`) are fine. A tag with template code between its attributes is not judged.
- **Validation rules `unsupported-css` and `unsupported-html`: what you wrote that major email clients do not support, with the clients.** `unsupported-css` reads the `style` attributes and the `<style>` blocks of the template and reports flexbox, grid, `gap`, `position`, `float`, CSS variables, `calc()`, `clamp()`, `min()`, `max()`, `light-dark()`, `lch()` and `oklch()` colors, `rgb()` without commas, `aspect-ratio`, `object-fit`, `transform`, the logical properties such as `margin-inline-start`, and the `rem` unit. `unsupported-html` reports `<picture>`, `<svg>`, `<audio>`, `<form>`, `<object>`, a WebP or AVIF image and an image as base64. A finding has a line and a column and names the clients: `gap is not supported in Outlook (Windows) and Yahoo Mail`. The clients come from the data of [Can I email](https://www.caniemail.com/) for Apple Mail, Gmail, Outlook, Yahoo Mail and Samsung Email. Content inside `<not-outlook>` and CSS inside a media query do not reach Outlook for Windows, so a feature that only Outlook for Windows fails is not reported there. `bin/update-client-support.py` takes in newer data.
- **Right-to-left emails: the stylesheet variable `$global-text-direction`.** `rtl` (`--var global-text-direction=rtl`) turns the grid around for an email in Arabic, Hebrew, Persian or Urdu: a row starts on the right, text starts on the right, the offsets push from the right, and the first item of a menu and the rule of a quote are on the right. The wrapper, container and row tables get `direction: rtl` in their style, because some mail clients take the `dir` attribute off a table. Write `dir="rtl"` on the `<html>` tag too. A class that names a side, as `text-left`, keeps that side. The default is `ltr`, and the stylesheet is then the same as before.
- **Background images on `<wrapper>` and `<column>`**: `background` takes the address of an image and `bg-color` a color that shows where the image does not. `<wrapper background="band.jpg" bg-color="#1d3557">` is a band with an image from edge to edge. Every mail client but Outlook for Windows shows the CSS background, and Outlook for Windows gets the same image as VML. For a column, the VML needs the width of its content in pixels: give it in `bg-width`. Without it, Outlook for Windows shows `bg-color`. `<hero>` has `bg-color` too.
- **The dark rules also apply in the dark mode of Outlook.com and the Outlook apps.** These clients change the colors of an email themselves, also when the system is light, and mark what they changed with `data-ogsc` and `data-ogsb`. The stylesheet has its dark rules a second time for these attributes, so the email gets the dark colors of the theme. This adds about 3 KB to the CSS that is left over. The variable `$dark-mode-outlook` set to `false` leaves the copy out.
- Validation rule `missing-lang`: the `<html>` tag has no `lang` attribute, so a screen reader cannot tell which language to read the email in. It is a rule for a whole email. The layout of `inky init` has `lang="en"`.
- **The variable `$global-gutter-outer` sets the space on the outside of a row**: left of its first column and right of its last one. The default is `$global-gutter` (16 pixels) in the full stylesheet, so a whole email does not change. Set it to `0` for an email whose container has its own padding. On a small screen, a column that is a line of its own gets this space on both sides.

### Changed

- **Text gets no hyphens.** The rule `td, th { hyphens: auto }` is gone. A mail client hyphenates only when the email names its language, so an email with `<html lang="en">` broke plain words, such as "do-mains", and one without `lang` did not. A word that is too long for its cell still breaks, through `word-wrap: break-word`. For hyphens in narrow columns, add `td, th { hyphens: auto; -webkit-hyphens: auto; }` to the styles of the email.
- **Breaking: the variables `$hr-width`, `$hr-border`, `$hr-margin` and `$hr-align` are gone.** They are from Foundation for Emails and styled nothing but the v1 tag `<h-line>`. The line of a `<divider>`, an `<hr>` and an `<h-line>` is `$divider-border`, and the space around it is the `spacing` attribute. A build that gets one of the four in its `variables` option fails with "The stylesheet has no variable", and a `<style type="text/scss">` block that sets one gets a build warning: set `$divider-border`. The Sass mixin `h-line` is gone too.
- **`<h-line>` is built as a `<divider>`.** It has the rows of space of a divider and takes `spacing`. It keeps the class `h-line`, so a stylesheet that names the class still works.
- **A plain `<hr>` is a divider.** `<hr>` is another name for `<divider>`, so a mail body that comes from Markdown gets the line of the theme (`$divider-border`) with 20px of space above and below it. Before, an `<hr>` went to the output as written and had no look from Inky. `<hr spacing="8">` and `<hr class="dashed">` work as on `<divider>`; other attributes of an `<hr>` are not kept. To keep a plain `<hr>`, wrap it in `<raw>`.
- **The default fonts are the fonts of the system the email is read on.** `$body-font-family` was `Helvetica, Arial, sans-serif`. It is now `-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif`: San Francisco on Apple, Segoe UI on Windows, Roboto on Android, and Helvetica or Arial where none of these is installed. Headings and buttons take the same font. `$code-box-font-family` was `Consolas, Menlo, Monaco, 'Courier New', monospace`. It is now `ui-monospace, SFMono-Regular, Menlo, Consolas, monospace`. Text can have a different width than before, so a line can break at a different place. For the old look, set `$body-font-family: Helvetica, Arial, sans-serif;` in your theme.
- **Breaking: every button takes its corners from `$button-radius`, and the `radius` and `rounded` flags are gone.** Before, `<button radius>` and `<button rounded>` gave one button round corners, and `$button-radius` did nothing for a button without the flag. Corners are a choice for the whole email, so they are now a setting of the theme: `$button-radius: 4px` rounds every button, and `500px` gives a pill. The default is `0`, a square button, which is what a button without a flag was. The variables `$button-rounded` and `$global-rounded` are gone: write `500px` where your own Sass used `$global-rounded`. `inky validate` reports `<button radius>` and `<button rounded>` under `unknown-attribute`, and `class="radius"` and `class="rounded"` on a button under `v1-syntax`, each with the variable to set. `inky migrate` takes the two classes off and says how many buttons had one. `radius="8"` on a bulletproof button stays: it is the radius for Outlook for Windows, which does not read the variable. Its default is now `0`, where it was `3`, so that a button is square in every client until you ask for corners. A button with a radius has `border-collapse: separate` on its inner table, so that the border follows the corners.
- **`missing-container` no longer reports a page that has a layout table of its own.** A host that puts Inky tags into its own HTML page has a table that sets the width of the email, so the page needs no `<container>`, and the rule reported every such email. The page table of an Inky email (`table.body`) and a table inside a component do not count as a layout.
- **The rule `outlook-unsupported-css` is gone. `unsupported-css` takes its place.** The old rule read the built email, so it reported the `border-radius` that Inky's own `<button>` writes, it had no line, and it only knew Outlook. If you turn it off by name (`--disable outlook-unsupported-css`, `disable_rules`), take the name out: an unknown rule name is an error.
- **A background image is written as the `background` shorthand and as the long properties.** `<hero>` wrote `background-image` and `background-size: cover`. The Gmail apps do not read `background-size` for an account that is not Google's, so the image was shown at its own size there. They read the size in the shorthand, so the style now starts with `background: url('…') center center / cover no-repeat`. The long properties come after it, for Yahoo and AOL, which do not read the size in the shorthand.
- **`background` on a `<column>` is the background image of the column.** Before, the attribute was copied to the outer cell of the column as it was. It is now on the cell of the content, with the CSS for the mail clients that do not read the attribute.
- **The color of a `<blockquote>` is written as `border-color`.** It was `border-left-color`. The table has one border, the rule, so the look is the same, and the color also reaches the rule when it is on the right in a right-to-left email.
- **`style-block-too-large` reports a `<style>` block over 16 KB.** The limit was 8 KB. Gmail takes a block out when it is over 16 KB.
- **With the component styles (`framework_css: "components"`), a row has no gutter on its outside.** The first column has no padding on its left and the last one none on its right. Before, each had 16 pixels there, on top of the space that the email around them has at its sides, so the columns did not line up with the text around them. The gutter between two columns is 16 pixels as before. On a small screen, a stacked column has no padding at its sides, and two columns that stay side by side have 16 pixels between them, where they had 32. To get the outer gutter back, set the variable `global-gutter-outer` to `16px`.

### Fixed

- **`<h-line>` draws one line.** Two rules styled it: the rule of the divider, and an old rule that added a second, black line 40 pixels below the first.
- **A button keeps the color of its text in dark mode.** The dark rule for links, `a { color: $dark-link-color }`, also matched the link of a button. A blue button got light blue text, and a button with dark text on a light color got text that could not be read. A second dark rule, `table.button a`, now gives the link of a button `$button-color` back. A hollow button has no background, so its text still gets `$dark-link-color`. A button whose text color comes from a class or a `style` of your own gets `$button-color` in dark mode: add a dark rule for it. The stylesheet has no `:not()` with more than one simple selector in it, such as `a:not(table.button a)`: Gmail drops the whole `<style>` block of an email that has one, and with it the phone rules.
- **A container with no background stays that way in dark mode.** With `$container-background: transparent` a container is a place on the page, such as a logo above the sheet or a footer below it. The dark rules gave every container `$dark-container-background`, so these became dark sheets. The rule is left out now when the container background is transparent.
- **A quote with a background can be read in dark mode.** Dark mode changed only the rule of a `<blockquote>`. A quote with `$blockquote-background: #fff4ed`, or with the `background` attribute, kept its light background under the light text of dark mode. It now gets the dark background of a callout, and with the component styles it sets the color of its own text and links. The author line keeps `$dark-muted-color`.
- **A card with a background can be read in dark mode.** Dark mode changed only the border of a card. A card with `$card-background: #fff` stayed white under the light text of dark mode. It now gets `$dark-container-background`, and with the component styles it sets the color of its own text and links.
- **Small print stays muted in dark mode.** `<p class="small">` got the color of normal text. `small` and `.small` now get `$dark-muted-color`.
- **The hover color of a link follows `$anchor-color`.** `$anchor-color-hover` was 10% darker than `$primary-color`, so a theme that set only `$anchor-color` got a hover and active color from the primary color. It is now 10% darker than `$anchor-color`. With the defaults the color is the same as before.
- **A link in a paragraph no longer gets `margin:default;Margin:default` in its style.** `default` is not a CSS value, so mail clients dropped the declaration, but it was on every such link of every email. The rule is gone from the stylesheet.
- **A Sass error names the line as you wrote it.** The build puts the `variables` of its options before your Sass in one file, and the error gave the line of that file: an error on line 3 of a block was on line 6 of `.//embedded/scss/__entry.scss` with three variables. The error now says `line 3 of the SCSS block`, `line 3 of SCSS block 2` when the email has more than one block, or `line 3 of theme.scss` for a linked file, and shows the line. An error in the value of a variable names the variable. An error in a line of Inky's stylesheet names the file as `inky/settings/_settings.scss` and says that the value of a variable is the likely cause.
- **`@warn` and `@debug` in your Sass are warnings of the build.** Before, the Sass compiler printed both to the error output of the process, where a host such as a PHP or Node server does not look. They are now in `warnings`, with the line: `Sass @warn in line 2 of the SCSS block: the theme is old`.
- **A process that builds many emails no longer grows by about 250 KB with each build.** Each build compiled the Sass of the framework again, and the Sass compiler (grass 0.13) does not give back the memory of a compile. A build now keeps the stylesheet it compiled, for the 32 most recent combinations of the stylesheet, the variables and the Sass of the template. A second build with the same theme compiles nothing, which also makes it about three times as fast (5 ms to 1.5 ms for a small email). A build still compiles each new combination once, so a host that writes different Sass into each email does not gain from this.
- **A `<style type="text/scss">` block compiles when its last declaration has no semicolon.** `<style type="text/scss">$primary-color: #7c2d12</style>` is valid Sass, but the build failed with `expected ";"` and showed a line of Inky's own. The same is true of a linked `.scss` file, and of a block that another block follows.
- **A SCSS block is read when its `<style>` tag has more than the `type` attribute.** `<style type="text/scss" id="theme">`, `<style media="all" type="text/scss">`, `<style type=text/scss>` and `<style type="text/scss; charset=utf-8">` were not read as SCSS, with no warning, so the theme of the block did nothing.
- **A text alignment class on a `<column>` aligns the text of the column.** `<column class="text-right">` put the class on the outer cell of the column, and the cell of the content inside it kept `text-align: left`, so nothing moved. This holds for `text-left`, `text-center`, `text-right` and the three `small-text-*` classes.
- **`$callout-padding` and `$menu-item-padding` take up to four values.** `--var "callout-padding=14px 16px"` wrote `padding-top: 14px 16px` on each side, which a mail client drops, and the build gave no warning. The values now go to the sides as in the CSS `padding` property.
- **`low-contrast` no longer reports a cell whose text is all in elements with a color of their own.** CSS inlining gives every cell the text color of the page. A cell with a dark background and white headings inside was reported with the dark text color that none of its text has. The rule now looks at the text that is shown in the two colors it compares.
- **With CSS inlining, the CSS that cannot be inlined is in the `<head>` of a whole email.** The `<style>` block with the media queries and the dark mode rules is at the end of the `<head>`. Before, it was moved to the end of the `<body>`, so that it did not count against the 102 KB that Gmail shows before it clips an email. But Gmail reads a `<style>` block in the `<head>` and not one in the `<body>`, so in Gmail the rules for small screens were lost: the columns did not stack on a phone, and the rules of a layout for a phone did not apply. A fragment has no `<head>`, so its block still comes after its markup. A host that puts a fragment into a page of its own should take the CSS out with `separate_css` and put it into the `<head>` of that page.
- **With the component styles (`framework_css: "components"`), the grid's rules for a small screen work in a layout that is not Inky's.** These rules asked for `table.body`, the page table of an Inky email, which a host's own layout does not have. So they never applied there: stacked columns did not line up, because each kept the padding it has side by side. The component styles now leave the page table out of these rules: the space of stacked columns, the small width of a `<container>`, collapsed rows, the `small-offset` classes, `show-for-large` and `hide-for-large` inside a `<container>`, and the widths in percent of a row inside a column. The rules name the tags of the components (`th.columns`, `table.container`), so a class of the host with the same name is not touched. The full stylesheet is the same as before, byte for byte.

## 2.0.0-beta.13

### Added

- **`variables()` lists the variables of the stylesheet**: `name`, `default`, `group` and, for some, a `description`. It is in every package (`inky.variables()`, `Inky::variables()`, `Inky.variables`, `Variables()` in Go, `inky_variables()` in the C library), and the CLI has `inky variables`, `inky variables <name>` and `inky variables --json`. Before, the list was only in `docs/styles.md`, which the packages do not ship. The dark mode variables have descriptions.
- **Build option `separate_css`** (`--separate-css`): the `<style>` blocks are taken out of the HTML, and their CSS is in the new `css` field of the result (`css` in Node, Python and Ruby, `$result->css` in PHP, `CSS` in Go). The CLI writes it to a `.css` file beside the HTML file. A host that puts a fragment into its own page can then place the CSS in its `<head>`. A block inside a conditional comment stays in the HTML.
- **Build option `trim_css`** (`--trim-css`): the stylesheet keeps only the rules for classes that the email uses. A fragment with one `<badge>` has no leftover CSS, where it had 6 KB of grid and dark mode rules before.
- **Stylesheet variable `dark-mode`**: `false` leaves every dark mode rule out (`--var dark-mode=false`, or `"variables": {"dark-mode": "false"}`), and the build adds no `color-scheme` meta tags.
- Validation rule `invalid-color`: a color attribute of a component (`color`, `text-color`, `bg-color`, `background`) whose value is not a CSS color, such as `<badge color="success">`. The value is written into a style as it is, so no mail client shows a color. In `components()`, such an attribute has `"value": "color"`.
- `inky watch` and `inky serve` take the build flags of `inky build`: `--components-css`, `--var`, `--disable` and `--fragment` are new for them. Before, these could only be set for them in `inky.config.json`.
- `inline_css` in `inky.config.json`: `false` is the same as `--no-inline-css`.
- **Node: `build(html, options)` runs the whole pipeline of `inky build` in the Node package.** The files of the template come from `basePath`, a directory, or from `files`, an object of path to content: `inky.build(source, { basePath: "src/emails", data, plain_text: true })`. The result has `html`, `text`, `warnings` and `components`, and is the same email as the CLI gives. A failed build throws an `Error` that has `warnings`. Before, the Node package had no `build`, because the WebAssembly module cannot read files. The module grows from 3.6 MB to 5.6 MB, as it now holds the SCSS compiler.
- Python and Ruby: `transform_with_data`, `transform_hybrid` and `to_plain_text`. The documentation listed them, but the packages did not have them.
- C library: `inky_last_error()` gives the reason why the last call on the thread returned null: data that is not valid JSON, a template that cannot be parsed, an argument that is null, or an internal error. It returns null when that call did not fail. PHP, Python and Ruby put the reason in the error they raise, where they said `inky native call failed (null result)`.
- Rust API: `Pipeline::process_with_files` runs a build with every file read through an `IncludeResolver`: the layout, includes, custom components, linked SCSS and linked CSS. A host without a file system can give the files from memory. `process_layout_with_resolver`, `extract_scss_sources_with_files` and `inline_css_with_files` are the single steps. Before, the layout and the linked stylesheets were read from disk directly, so only includes and custom components could come from a resolver.
- Rust API: `inky_core::build` has `BuildOptions`, `Builder` and `Built`: one build of one template, with validation, the plain text version and the components used. `inky_core::api` has the functions that answer in JSON, as the language bindings give them.

### Changed

- **A build option that Inky does not know is a warning.** `warnings` starts with a note for each one: `Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored.` Before, a misspelled option changed nothing and nothing was said. A key of `inky.config.json` that is not an option is named in the same way.
- **With the component styles (`framework_css: "components"`) and CSS inlining, a table or an image that the template writes itself gets no styles of the components.** The rules for bare `table`, `tr`, `td`, `th` and `img` tags go only to the markup that the components write, also when your own table is inside a `<column>` or a `<callout>`. Before, your own `<table>` got `border-collapse:collapse;padding:0;vertical-align:top;text-align:left` and your own `<img>` got `display:block;width:auto;max-width:100%` in its `style` attribute, where the CSS of the email around it could not change them. The full stylesheet styles every table, as before.
- **A `<divider>` has space above and below its line.** The table has a row of space before and after the line, 20 pixels high, with the height written on the cell as `<spacer>` writes its own. So the space is the same with any stylesheet and with none. The new attribute `spacing` changes it, and `<divider spacing="0">` gives the line alone. The cell of the line says inline that it has no height, so without the Inky stylesheet it is no longer as high as a line of text. The table has `width="100%"`, so a line from a stylesheet that is not Inky's is as wide as the place it is in. Before, the space was a margin on the cell of the line (`$divider-margin`), and a margin on a table cell does nothing, so a divider sat directly against the content around it. The variable `$divider-margin` is gone: a build that sets it is refused with the name of the nearest variable. `<h-line>` keeps its v1 markup.
- **Every table that a component writes has `cellpadding="0" cellspacing="0"`.** Before, alert, card, blockquote, accordion and hero had them, and container, wrapper, row, column, button, callout, menu, divider, spacer, social and block-grid did not, so without the Inky stylesheet a `<button>` sat a few pixels beside the text next to it. With the stylesheet the look is the same.
- With the component styles only, a component that gets a dark background in dark mode (container, wrapper, callout, alert) sets the color of its own text to `$dark-font-color` and of its links to `$dark-link-color`. Before, a callout went dark and its text and links kept the colors of the email around it, which are made for a light background. A button keeps the color of its own text.
- The message for a variable the stylesheet does not have points to `inky variables` and `variables()`, not to a file in the repository.
- **`transformWithData` is an error when the data is not valid JSON or the template cannot be parsed or rendered.** The error says why: `Invalid data JSON: ...` or `Template parse error: ...`. Node throws an `Error`, PHP a `RuntimeException`, Python an `InkyError` and Ruby an `Inky::Error`. `inky_transform_with_data` in the C library returns null, and `inky_last_error()` gives the reason. The Go package (`inky-go`) returns `(string, error)` from `TransformWithData`, where it returned a string that was empty on failure. Before, the C library returned the email with nothing merged, and Node returned an HTML comment with the error as the whole email. An email with its blanks not filled in is not returned any more.
- **A data file for one template that is not valid JSON fails the build of that template** (`--data` with a directory). Before, the template was built without its data and nothing was said.
- The C library refuses a validation or build option of the wrong kind, as the Node package did: `"columns": 0`, `"fragment": "yes"` or `"disable": "missing-alt"` gives `{"ok": false, "error": "..."}` and the error names the key. Before, some of these were accepted or reported without the key.
- An error in `inky.config.json` names the key: `columns takes a whole number, 1 or more`. An unknown `framework_css` mode is reported when the file is read.
- `inky watch` and `inky serve` keep the last data that was read when the data file stops being valid JSON, and print the error. Before, they went on without data.
- `inky validate` on stdin merges the data file of the project's `inky.config.json`, as it does for a file. `inky build --plain-text -o out.html` on stdin writes `out.txt`, as it does for a file.
- The C library and the WebAssembly module call the same functions in `inky-core`. Before, each had its own copy of the option parsing, the validation call and the data merge, and the copies had drifted apart.
- Validation reads a template once: every check gets the same parsed template and the same parsed email. Before, each check parsed it for itself: 23 times for one build, where 2 are enough for a template without a layout or raw blocks. On a 124 KB template, `inky validate` and `inky build` each take 96 ms where they took 251 ms. The findings are the same.
- Each validation rule is listed together with its check (`validate/rules.rs`). A rule that is turned off, or left out for a fragment, is not checked. Before, every check ran and its findings were removed afterwards, and a rule could be in the list without a check.
- The CLI builds through `inky_core::build::Builder` with one set of options for every command. Its commands return a result to `main` and no longer end the process themselves; `watch` and `serve` share one file watcher.

- **A component that copies attributes to its output copies every one that it does not read itself.** These are container, row, column, wrapper, button, spacer, callout, menu, item, social, card, alert, badge, accordion and blockquote. Before, one list of attribute names was dropped by all components, so an attribute that one component reads was lost on every other one: `<row id="intro">` lost its `id`, a `<button title="...">` lost its `title`, and `<column align="center">` lost the `align` that Inky v1 kept. Now `<row id="intro" title="Intro">` gives `<table id="intro" title="Intro" class="row">`. If a template has such an attribute on a component, it is now in the output.
- The components are listed in one table (`components/registry.rs`): each one has its tag names, its render function, the attributes it reads and its catalog entry there. The renderer, `inky components` and the validator read that table. Output and catalog are the same as before, apart from the attributes above.
- A tag name is looked up once for an `Inky`, not for each element, and the patterns that hold tag names are built once, not on each transform.

### Fixed

- **A `<card>` shows its border.** `table.card` has `border-collapse: separate`. Before, the card had collapsed borders, round corners and `overflow: hidden` together, and a browser such as Chrome painted no border at all.
- A self-closing component may hold `/>` or `>` in an attribute value: `<spacer height="10" title="a > b" />`. Before, the tag was not closed, or was closed inside the value, and the content after it was dropped from the email.
- Text that reads as one of the library's own placeholders, such as `###merge0###`, comes out as it was written. Before, it was replaced by the first template tag or `<raw>` block of the email. This also holds for a value that the data merge puts into the template.
- Ruby: a result is UTF-8 text. Before, it was marked as binary, and joining a result that holds a character such as `é` with other text raised `Encoding::CompatibilityError`.
- `<include>`, `<layout>` and custom component tags read an attribute in single quotes: `<include src='header.inky'>`. Before, the build stopped with "Include tag is missing src attribute", and a variable in single quotes was not passed on.
- `inky validate` reports `size-sm` and `size-lg` on `<spacer>` as `v1-syntax`. `inky migrate` renamed them, but the rule did not know them: the v1 names were listed twice. Both now read one list. The message for a v1 attribute names its tag: `<columns large="..."> is v1 syntax`, where it said `large="..." is v1 syntax`.
- A variable value that looks like a placeholder is left as it is. Before, `<include src="a.inky" note="$other$">` could have `$other$` replaced by another variable, and a value such as `$price|none$` became `none`.
- `inky watch` and `inky serve` see changes to a data file that is named without a directory (`--data data.json`). Before, the file was not watched, and a warning said so.
- `inky watch` does not rebuild in a loop when the output directory is inside the data directory.
- A renamed `<image>` tag (`Config.components.image`, Rust API) is transformed. Before, only the name `image` was.
- The catalog lists the other names of a tag as they are configured: a renamed `h_line` is the other name of `<divider>`, and a tag is not listed as its own other name.
- A build writes `<meta name="color-scheme">` and `<meta name="supported-color-schemes">` into the `<head>` when the styles have dark mode rules, as the styles guide says. Before, the tags were never written. A template that has its own `color-scheme` meta tag keeps it, and none is added.
- `<container align="left">` and `<wrapper align="left">` keep the `align` you give them in table output. Before, the value was dropped and the table was centered. An attribute such as `valign` or `data-align` no longer takes the `align="center"` off a container.
- `inky build` and `inky validate` judge the rules about a whole email (`missing-container`, `missing-preheader`) on the template with its layout, includes and custom components in place. Before, a template whose layout holds the `<container>` or the `<preheader>` got both warnings.

## 2.0.0-beta.12

### Security

- **Merge data is escaped for HTML. Breaking.** With `--data`, `transformWithData()` or the `data` build option, `{{ name }}` inserted the value as written, so a `<` or a `"` in a name became markup or left its attribute. A value is now escaped in text and in attributes. For a value that is HTML you made yourself, write `{{ body | safe }}`. The `e` filter still works. Links keep their slashes: Inky does not write `/` as `&#x2f;`.
- **Components now encode attribute values when they write them into the output.** The HTML parser decodes an attribute value, and several components wrote it back as it was. A value with a `"`, a space, a `<` or a `;` could then add an attribute, an element or a CSS declaration to the email: a blockquote `cite`, a card `title`, a hero `background`, a button `target`, colors and sizes on alert, badge, spacer, video and social. If you put values from users into component attributes, update.
- `<image>` encodes its `src`, `alt`, `class` and `width` too. A value in single quotes with a `"` in it could add an attribute to the `<img>`, and a `>` inside a quoted value ended the tag early.
- Theme variables passed with `--var` or the `variables` option are checked before they reach the SCSS compiler. A value may hold letters, digits, spaces and `# , . % ' " ( ) - _`, and may call `rgb()`, `rgba()`, `hsl()` and `hsla()` only. Anything else is refused, and so is a name the stylesheet does not have.

### Added

- **`<preheader>`** is the tag for the inbox preview text. `<preview>` still works as another name for it.
- **Build a part of an email.** `inky build --fragment` (config `fragment`, library option `fragment`) gives output with no `<html>`, `<head>` or `<body>`, for a system that wraps the result in its own layout. Before, a build with CSS inlining always wrapped a fragment in a page.
- **Component styles only.** `--components-css` (config and library `framework_css: "components"`) uses the styles of the grid and the components, with their responsive and dark mode rules, and leaves out the typography and the rules for bare elements such as `body`, `h1` and `p`.
- **Theme variables without a stylesheet.** `--var primary-color=#ff6600` (config `variables`, library option `variables`) sets stylesheet variables from plain values.
- **`inky components`** lists the components. `inky components <tag>` shows the attributes with their defaults and an example, and `--json` gives the list to a program. Each entry says whether the tag is new in v2 (`since`), whether it is also a standard HTML tag (`html_element`) and its other names (`aliases`). In the libraries: `components()`.
- **`inky rules`** lists the validation rules. `inky rules <id>` explains one, and `--json` gives the list to a program. In the libraries: `rules()`.
- **Validation says where and how to fix.** A finding has the `line`, `column`, the `element` as written and a `fix`, in the terminal and in `--json`. There is now one finding for each element: three images without `alt` give three findings, where there was one with a count.
- Validation: `--disable <rule>` (config `disable_rules`, library option `disable`) turns rules off, and `--fragment` skips the rules that only make sense for a whole email (`missing-container`, `missing-preheader`, `spam-missing-unsubscribe`). `inky validate --strict` fails on warnings.
- Validation: new rule `unknown-tag` for a tag that is neither HTML nor an Inky component, with the nearest name as the fix (`<calout>`: "Did you mean `<callout>`?"), and new rule `column-size` for a column size outside the grid.
- `build --json` and `validate --json` list the components each template uses, with counts, and mark the standard HTML tags that Inky took over. In the libraries, a build result has `components`; Node has `componentsUsed(html)`.
- `<blockquote>`: an `author` attribute, a `background` attribute, and a `cite` that is an address makes the author a link.
- Stylesheet variables for blockquote, alert, card and badge (`$blockquote-*`, `$alert-box-*`, `$card-*`, `$badge-*`), with dark mode rules. See the [Style Reference](docs/styles.md).
- `inky migrate` prints a note for each `<blockquote>` and `<video>` it finds: they were plain HTML in v1 and are components in v2. `migrateWithDetails()` returns the notes in `notes`.
- A guide for AI agents, [docs/agents.md](docs/agents.md). Every package ships it as `AGENTS.md`, and `inky init` writes it into the project's `AGENT.md`, which is now also linked as `AGENTS.md`.
- PHP, Python and Ruby: `validate` takes options, and `components()` and `rules()` are new. PHP's `DriverInterface` gains `validateWithOptions()`, `components()` and `rules()`, which custom drivers must add.
- Go (`inky-go`): `ValidateWithOptions()`, `Components()` and `Rules()`; `BuildOptions` has `Fragment`, `Variables` and `FrameworkCSSMode`; a `Diagnostic` has `Line`, `Column`, `Element` and `Fix`; a `BuildResult` has `Components`.
- `libinky`: `inky_validate_with_options`, `inky_components` and `inky_rules`. `inky_build` accepts `framework_css` as a string, `variables` and `fragment`, and returns `components`.
- **The PHP package now includes the Inky engine.** `composer require foundation/inky` brings `libinky` with it for macOS (Apple silicon and Intel), Linux with glibc (x86-64 and ARM64), Alpine Linux (x86-64 and ARM64) and Windows (x86-64), so there is nothing to build or download. Before, the package looked for the library only in the Inky source tree, `/usr/local/lib` and `/usr/lib`. On other systems, set the new `INKY_LIB_PATH` environment variable to a library you built.
- **PHP: support for `ffi.enable=preload`, PHP's default.** The package ships a `preload.php` for `opcache.preload`, for servers that do not want to set `ffi.enable=true`.
- PHP: `Inky::transformWithData()`, `Inky::transformHybrid()` and `Inky::toPlainText()`. The documentation listed them, but the package did not have them. `DriverInterface` gains the matching methods, which custom drivers must add.
- PHP: `FfiDriver::whyUnavailable()` returns the reason FFI cannot be used, or `null`.
- Release downloads: `libinky` for Alpine Linux (`libinky-x86_64-unknown-linux-musl.tar.gz` and `libinky-aarch64-unknown-linux-musl.tar.gz`) and for Windows (`libinky-x86_64-pc-windows-msvc.tar.gz`, which holds `inky.dll`).

### Changed

- **Blockquote, alert, card and badge get their look from the stylesheet.** They had it in inline styles, which a theme could not change. `transform()` alone now gives these four components with classes and no look of their own, as it does for the grid and the button. Use `build`, `transformInline` with the Inky stylesheet, or your own CSS for the classes `blockquote`, `alert`, `card` and `badge`.
- **Blockquote text is upright.** It was italic. Set `$blockquote-font-style: italic` to get the italic back.
- **Alert colors follow the theme.** `info`, `success`, `warning` and `error` are a light tint of `$primary-color`, `$success-color`, `$warning-color` and `$alert-color`. They were four fixed colors.
- **The preheader goes to the start of the `<body>`** wherever it is in the template, holds plain text only, and only the first one is used. It is hidden in more ways (`display: none`, `opacity: 0`, `max-width: 0`, `color: transparent`, `mso-hide: all`) and padded to the length of an inbox preview line, so the first words of the body do not show after it.
- **`inky validate` exits with 1 only when there is an error.** It exited with 1 on any finding, so a warning failed a script. Add `--strict` for the old behavior.
- `inky validate` prints `file:line:column` and the fix for each finding.
- **An `inky.config.json` that cannot be parsed is now an error.** Inky ignored the whole file without a word and built with the defaults.
- `inky init`: the layout uses `<preheader>`.
- PHP, Python and Ruby: `migrateWithDetails()` has a `notes` list. Node: `validate()` throws on an option that is not valid.
- **The `libinky` downloads for Linux now need glibc 2.17 or newer.** The x86-64 build needed glibc 2.34, so it failed to load on AlmaLinux 8, Debian 11, Ubuntu 20.04 and Amazon Linux 2.
- The `libinky` downloads are about half the size (5 to 6 MB each): they are built with link-time optimization and for size, and without debug symbols. A render of a 40-row email took 2.5 ms, against 2.2 ms before.
- PHP: `FfiDriver::isAvailable()` no longer returns `true` when `ffi.enable=preload` and the code runs in a web request without the preload script. It did, and the first Inky call then failed with an `FFI\Exception`. The exception Inky throws in that case now says which `php.ini` setting to change.

### Fixed

- `<menu align="center">` gives the same output as `<center><menu>`, which is what `inky migrate` turns it into. Before, the migrated menu lost its centering.
- A `{{ ... }}` expression is written back exactly as it was, in text and in attributes, like `<% %>` and `{% %}` already were. Before, `{{ a < b }}` in text could be read as a tag.
- A `<raw>` block inside a component attribute (`<button href="<raw>...</raw>">`) is restored.
- A `<style>` block inside a conditional comment in the `<head>` keeps its comment when CSS inlining moves it. Before, an Outlook-only style applied to every client.
- `inky build <directory>` names the template, not the output file, next to a finding's line and column.
- The plain-text version has the preheader text without its invisible padding.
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
