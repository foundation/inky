---
raw: true
title: "Style Reference"
description: "Inky's built-in SCSS framework for responsive email styles. Override variables for colors, typography, spacing, and dark mode."
nav_group: "Features"
nav_order: 2
---

# Style Reference

Inky includes a built-in SCSS framework for responsive email styles. You can override any variable to customize your emails.

## How to Override

Add a `<style type="text/scss">` block in your layout's `<head>`, or link to an external `.scss` file:

```html
<style type="text/scss">
$primary-color: #ff6600;
$global-width: 640px;
$body-font-family: Georgia, serif;
</style>
```

```html
<link rel="stylesheet" href="theme.scss">
```

Only variables you override are changed — everything else keeps its default value.

A template can have more than one block: one in the `<head>` of its layout and one in its own body, for example. When two blocks set the same variable, the later one in the email wins, so a template can change the theme of its layout. A linked `.scss` file is read before every block, wherever its `<link>` tag is, so a block wins over the file.

When the Sass has an error, the build fails and the error names the line as you wrote it: "line 3 of the SCSS block", "line 3 of SCSS block 2" when the email has more than one, or "line 3 of theme.scss" for a linked file. An error in a line of Inky's own stylesheet most often comes from the value of a variable, such as a color where the stylesheet adds two sizes.

What your Sass says with `@warn` and `@debug` is in the warnings of the build, with the same line: `Sass @warn in line 2 of the SCSS block: the theme is old`.

A block that sets a variable the stylesheet does not have, and does not use it in its own Sass, changes nothing. The build says so in a warning, and names the nearest variable: `$buton-radius` gives "Did you mean 'button-radius'?". A variable that you define and use yourself is fine.

### Variables without a stylesheet

You can also set variables from outside the template. This is the way for a program that has a theme as plain values, such as a brand color from a settings screen.

```bash
inky build email.inky --var primary-color=#ff6600 --var global-radius=6px
```

In `inky.config.json`:

```json
{
  "variables": {
    "primary-color": "#ff6600",
    "global-radius": "6px"
  }
}
```

In a library, pass them to `build` as the `variables` option (see [Language Bindings](bindings.md#build-pipeline)).

Write the name without the `$`. A value is one plain CSS value: a color, a size, a font list. It may hold letters, digits, spaces and `# , . % ' " ( ) - _`, and the only functions it may call are `rgb()`, `rgba()`, `hsl()` and `hsla()`. Inky refuses anything else, so a value from a user cannot add CSS or markup of its own.

Inky also refuses a name the stylesheet does not have, and suggests the nearest one: `primary-colour` gives "Did you mean 'primary-color'?". A variable that your own `<style type="text/scss">` block assigns is accepted.

`inky variables` lists every variable with its default, and `inky variables primary-color` shows one. In a library, `variables()` gives the same list: `name`, `default`, `group` and, for some, a `description`.

A `<style type="text/scss">` block in the template still wins over these variables.

### Component styles only

The full stylesheet also styles the page: the `<body>`, headings, paragraphs and links. That is right for a whole email. It is wrong when Inky builds a part of an email that another system wraps, because those rules would restyle the text around your part.

```bash
inky build part.inky --fragment --components-css
```

`--components-css` (config key `"framework_css": "components"`, library option `framework_css: "components"`) keeps the grid, the buttons and every other component, with their responsive and dark mode rules. It leaves out the typography and the rules for bare elements such as `body`, `h1` and `p`. Plain text keeps the look of the email around it.

| Mode | CLI | Config / library | What you get |
|------|-----|------------------|--------------|
| Full (default) | -- | `true` or `"full"` | Everything |
| Components | `--components-css` | `"components"` | Grid and components, no page or typography rules |
| None | `--no-framework-css` | `false` or `"none"` | No Inky styles |

**The grid works in a layout that is not Inky's.** The full stylesheet writes the rules for a small screen for `table.body`, the page table of an Inky email. A layout of your own has no such table, so the component styles leave it out: columns stack, a `<container>` gets its small width, and a row inside a column has widths in percent. The class `show-for-large` hides its element on a small screen only inside a `<container>`, in both modes.

**A row has no gutter on its outside.** In a whole email, the first column of a row has a gutter on its left and the last one on its right. That is the space at the sides of the `<container>`, and all content is in columns, so it lines up. A layout of your own has its own space at the sides and content that is not in a column. So with the component styles a row has no outer gutter, and its columns line up with the text around them, side by side and stacked. The gutter between the columns stays. To get the outer gutter back, set the variable `global-gutter-outer` to `16px`. To remove it from a whole email, set it to `0`.

**Your own tables and images keep their look.** With the component styles and CSS inlining, the rules for bare `table`, `tr`, `td`, `th` and `img` tags go to the markup that the components write, and not to a table or an image that you wrote. This also holds for one inside a `<column>` or a `<callout>`. So a detail table in a receipt gets no `padding:0` or `text-align:left` in its `style` attributes, and the CSS of the email around it decides how it looks. A class of the framework on your own tag, such as `text-right`, still works. With the full stylesheet, every table gets these rules, as before. Without inlining, the rules stay in the `<style>` block as ordinary rules, which the CSS of the host can override.

### The CSS that is left over

Inlining cannot put every rule into a `style` attribute: media queries and the dark mode rules stay in a `<style>` block. In a whole email the block is at the end of the `<head>`. A fragment has no `<head>`, so its block comes after its markup.

Gmail reads a `<style>` block in the `<head>` and not one in the `<body>`. So when you put a fragment into a page of your own, take the CSS out with `separate_css` and put it into the `<head>` of that page. Otherwise the columns do not stack on a phone in Gmail.

Two options are for a host that puts the result into a page of its own.

- `--separate-css` (config key and library option `separate_css`) takes the `<style>` blocks out of the HTML. The CLI writes their CSS to a `.css` file beside the HTML file. A library gives it in the `css` field of the result, so the host can put it in the `<head>` of its page. A block inside a conditional comment (`<!--[if mso]>`) stays in the HTML. When the CLI writes to stdout, the CSS stays in the HTML.
- `--trim-css` (config key and library option `trim_css`) leaves out the rules of the stylesheet for classes that the email does not use. A part with one `<badge>` then has no leftover CSS, where it had 6 KB before; a part with a `<row>` and a `<column small="6">` keeps the `small-6` rule and not the other eleven. A rule without a class is always kept. Do not use it when classes are added to the HTML after the build, for example by a merge tag that your sending platform fills in.

## Global

The five colors of the theme are the default colors of [Yeti](https://www.foundationcss.com/yeti/), so an email and a page look alike. White text on each has a contrast of 4.5:1 or more. Up to 2.0.0-beta.14 the colors were brighter. To keep those:

```scss
$primary-color: #1a73b5;
$secondary-color: #777777;
$success-color: #3adb76;
$warning-color: #ffae00;
$alert-color: #ec5840;
```

| Variable | Default | Description |
|----------|---------|-------------|
| `$primary-color` | `#006bbb` | Primary brand color (buttons, links, accents) |
| `$secondary-color` | `#7750b1` | Secondary color |
| `$success-color` | `#1b7e2a` | Success state color |
| `$warning-color` | `#955b00` | Warning state color |
| `$alert-color` | `#af3c3a` | Alert/error state color |
| `$light-gray` | `#f3f3f3` | Light gray |
| `$medium-gray` | `#cacaca` | Medium gray |
| `$dark-gray` | `#8a8a8a` | Dark gray |
| `$black` | `#0a0a0a` | Black |
| `$white` | `#fefefe` | White |
| `$global-text-direction` | `ltr` | The direction the email is read in: `ltr` or `rtl`. See [Right to left](#right-to-left) |

### Right to left

For an email in Arabic, Hebrew, Persian or Urdu, set the direction to `rtl` and write `dir="rtl"` on the `<html>` tag:

```html
<html lang="ar" dir="rtl">
```

```bash
inky build src -o dist --var global-text-direction=rtl
```

Or in your stylesheet: `$global-text-direction: rtl;`. In a build call of a package: `"variables": {"global-text-direction": "rtl"}`.

With `rtl`:

- A row starts on the right. Its first column is the one on the right, and the outer gutter and the gap between columns are on the matching sides.
- Text starts on the right: `text-align: right` where the stylesheet has `text-align: left`.
- `large-offset-N` and `small-offset-N` push a column away from the right.
- The first item of a `<menu>` is on the right, and the rule of a `<blockquote>` is on the right.
- The wrapper, container and row tables have `direction: rtl` in their style, and so has the page. Some mail clients take the `dir` attribute off a table.

A class that names a side keeps that side: `text-left`, `text-right`, `float-left`, `float-right`, `small-text-left`, `text-pad-left`.

The variable does not write the `dir` attribute. Write it yourself, so that the punctuation and the numbers of the text are in the right place too.

## Layout

| Variable | Default | Description |
|----------|---------|-------------|
| `$global-width` | `580px` | Maximum email width |
| `$global-width-small` | `95%` | Width on small screens |
| `$global-gutter` | `16px` | Gutter between columns |
| `$global-gutter-small` | `$global-gutter` | Gutter on small screens |
| `$global-gutter-outer` | `$global-gutter`, and `0` with the component styles | Space on the outside of a row: left of its first column and right of its last one |
| `$global-padding` | `16px` | Default padding |
| `$global-margin` | `16px` | Default margin |
| `$global-radius` | `3px` | Default border radius |
| `$global-breakpoint` | `$global-width + $global-gutter` | Responsive breakpoint |
| `$body-background` | `$light-gray` | Page background color |
| `$container-background` | `$white` | Container background color. With `transparent` a container is a place on the page and not a sheet, and it gets no background in dark mode either |
| `$container-radius` | `0` | Container border radius |

## Grid

| Variable | Default | Description |
|----------|---------|-------------|
| `$grid-column-count` | `12` | Number of columns in the grid |
| `$column-padding-bottom` | `$global-padding` | Bottom padding on columns |
| `$block-grid-max` | `8` | Maximum items in a block grid |
| `$block-grid-gutter` | `$global-gutter` | Gutter between block grid items |

## Typography

| Variable | Default | Description |
|----------|---------|-------------|
| `$body-font-family` | `-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif` | Body font stack. The font of the system the email is read on: San Francisco on Apple, Segoe UI on Windows, Roboto on Android |
| `$global-font-color` | `$black` | Default text color |
| `$global-font-size` | `16px` | Base font size |
| `$global-font-weight` | `normal` | Base font weight |
| `$global-line-height` | `130%` | Base line height |
| `$body-line-height` | `$global-line-height` | Body line height |
| `$header-font-family` | `$body-font-family` | Heading font stack |
| `$header-font-weight` | `$global-font-weight` | Heading font weight |
| `$header-color` | `inherit` | Heading color |
| `$header-margin-bottom` | `10px` | Space below headings |
| `$h1-font-size` | `34px` | H1 size |
| `$h2-font-size` | `30px` | H2 size |
| `$h3-font-size` | `28px` | H3 size |
| `$h4-font-size` | `24px` | H4 size |
| `$h5-font-size` | `20px` | H5 size |
| `$h6-font-size` | `18px` | H6 size |
| `$paragraph-margin-bottom` | `10px` | Space below paragraphs |
| `$lead-font-size` | `20px` | Lead paragraph size |
| `$lead-line-height` | `160%` | Lead paragraph line height |
| `$small-font-size` | `80%` | Small text size |
| `$small-font-color` | `$medium-gray` | Small text color |
| `$text-padding` | `10px` | Text utility padding |
| `$pre-color` | `#ff6908` | Preformatted text color |
| `$font-scale` | `1.2` | Font scale factor |
| `$stat-font-size` | `40px` | Stat/number display size |

### Subheaders

Subheaders are secondary text inside headings, styled with the `<small>` tag:

```html
<h2>Order Confirmed <small>Thank you for your purchase</small></h2>
```

The `<small>` text renders smaller and muted, controlled by these variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `$subheader-lineheight` | `1.4` | Subheader line height |
| `$subheader-color` | `$dark-gray` | Subheader color |
| `$subheader-font-weight` | `$global-font-weight` | Subheader font weight |
| `$subheader-margin-top` | `4px` | Space above subheaders |
| `$subheader-margin-bottom` | `8px` | Space below subheaders |

## Links

| Variable | Default | Description |
|----------|---------|-------------|
| `$anchor-text-decoration` | `none` | Link text decoration |
| `$anchor-color` | `$primary-color` | Link color |
| `$anchor-color-visited` | `$anchor-color` | Visited link color |
| `$anchor-color-hover` | 10% darker than `$anchor-color` | Hover link color |
| `$anchor-color-active` | `$anchor-color-hover` | Active link color |
| `$remove-ios-blue` | `true` | Strip iOS auto-detected link styling (dates, phone numbers, addresses — see [Email Guide](../email-guide#ios-auto-detected-links)) |

## Buttons

| Variable | Default | Description |
|----------|---------|-------------|
| `$button-background` | `$primary-color` | Button background |
| `$button-color` | `$white` | Button text color |
| `$button-color-alt` | `$medium-gray` | Button alt text color |
| `$button-font-weight` | `bold` | Button font weight |
| `$button-margin` | `0 0 $global-margin 0` | Button margin |
| `$button-border` | `2px solid $button-background` | Button border |
| `$button-radius` | `0` | Corner radius of every button. `500px` gives a pill. A bulletproof button also takes `radius="8"`, in pixels, for Outlook for Windows |

### Button Sizes

The `$button-padding` and `$button-font-size` variables are maps with size keys:

```scss
$button-padding: (
  tiny: 4px 8px,
  small: 5px 10px,
  default: 8px 16px,
  large: 10px 20px
);

$button-font-size: (
  tiny: 10px,
  small: 12px,
  default: 16px,
  large: 20px
);
```

### Button Hover Colors

| Variable | Default | Description |
|----------|---------|-------------|
| `$button-background-hover` | 10% darker than primary | Primary button hover |
| `$button-secondary-background-hover` | 10% darker than secondary | Secondary button hover |
| `$button-success-background-hover` | 10% darker than success | Success button hover |
| `$button-alert-background-hover` | 10% darker than alert | Alert button hover |
| `$button-warning-background-hover` | 10% darker than warning | Warning button hover |

## Callouts

| Variable | Default | Description |
|----------|---------|-------------|
| `$callout-background` | `$white` | Default callout background |
| `$callout-background-fade` | `85%` | How much to lighten colored callouts |
| `$callout-padding` | `10px` | Callout padding. One to four values, as the CSS `padding` property: `14px 16px` is 14 pixels above and below and 16 on each side |
| `$callout-padding-small` | `$callout-padding` | Callout padding on small screens |
| `$callout-radius` | `0` | Corner radius. `0` is square |
| `$callout-margin-bottom` | `$global-margin` | Space below callouts |
| `$callout-border` | `1px solid (darkened background)` | Default callout border |
| `$callout-border-primary` | `1px solid $primary-color` | Primary callout border |
| `$callout-border-secondary` | `1px solid $secondary-color` | Secondary callout border |
| `$callout-border-success` | `1px solid $success-color` | Success callout border |
| `$callout-border-warning` | `1px solid $warning-color` | Warning callout border |
| `$callout-border-alert` | `1px solid $alert-color` | Alert callout border |

## Dividers

| Variable | Default | Description |
|----------|---------|-------------|
| `$divider-border` | `1px solid $medium-gray` | The line of a `<divider>`, an `<hr>` and an `<h-line>` |

The space above and below the line is not a variable. It is the `spacing` attribute of the component, because a height in the markup holds in every mail client.

## Menu

| Variable | Default | Description |
|----------|---------|-------------|
| `$menu-item-padding` | `10px` | Menu item padding. One to four values, as the CSS `padding` property. The right side of an item is `$menu-item-gutter` |
| `$menu-item-gutter` | `10px` | Space between menu items |
| `$menu-item-color` | `$primary-color` | Menu item link color |

## Thumbnails

| Variable | Default | Description |
|----------|---------|-------------|
| `$thumbnail-border` | `solid 4px $white` | Thumbnail border |
| `$thumbnail-margin-bottom` | `$global-margin` | Space below thumbnails |
| `$thumbnail-shadow` | `0 0 0 1px rgba($black, 0.2)` | Thumbnail shadow |
| `$thumbnail-shadow-hover` | `0 0 6px 1px rgba($primary-color, 0.5)` | Thumbnail hover shadow |
| `$thumbnail-transition` | `box-shadow 200ms ease-out` | Thumbnail hover transition |
| `$thumbnail-radius` | `$global-radius` | Thumbnail border radius |

## Blockquotes

| Variable | Default | Description |
|----------|---------|-------------|
| `$blockquote-border` | `4px solid $medium-gray` | The rule on the left |
| `$blockquote-padding` | `0 0 0 $global-padding` | Padding of the quote |
| `$blockquote-background` | `transparent` | Background of every quote. A quote with a background gets a dark one in dark mode |
| `$blockquote-padding-filled` | `$global-padding` | Padding of a quote that has a background |
| `$blockquote-font-style` | `normal` | Set to `italic` for an italic quote |
| `$blockquote-margin-bottom` | `$global-margin` | Space below the quote |
| `$blockquote-cite-color` | `$dark-gray` | Color of the author line |
| `$blockquote-cite-font-size` | `14px` | Size of the author line |
| `$blockquote-cite-gap` | `8px` | Space between the quote and the author line |

## Alerts

The names start with `$alert-box` because `$alert-color` is already the theme's color for errors.

| Variable | Default | Description |
|----------|---------|-------------|
| `$alert-box-padding` | `12px $global-padding` | Padding |
| `$alert-box-radius` | `$global-radius` | Corner radius |
| `$alert-box-margin-bottom` | `$global-margin` | Space below the alert |
| `$alert-box-color` | `$global-font-color` | Text color |
| `$alert-box-background-fade` | `85%` | How much to lighten the type color for the background |
| `$alert-box-info` | `$primary-color` | Color of a `primary` alert. `info` is the older name of the type |
| `$alert-box-success` | `$success-color` | Color of a `success` alert |
| `$alert-box-warning` | `$warning-color` | Color of a `warning` alert |
| `$alert-box-error` | `$alert-color` | Color of an `alert` alert. `error` is the older name of the type |

## Cards

| Variable | Default | Description |
|----------|---------|-------------|
| `$card-background` | `transparent` | Background. A card with a background gets `$dark-container-background` in dark mode |
| `$card-border` | `1px solid #e0e0e0` | Border |
| `$card-radius` | `$global-radius` | Corner radius |
| `$card-padding` | `$global-padding` | Padding of the title and the body |
| `$card-margin-bottom` | `$global-margin` | Space below the card |
| `$card-title-font-size` | `18px` | Title size |
| `$card-title-font-weight` | `bold` | Title weight |

## Badges

| Variable | Default | Description |
|----------|---------|-------------|
| `$badge-background` | `#333333` | Background |
| `$badge-color` | `$white` | Text color |
| `$badge-padding` | `2px 8px` | Padding |
| `$badge-radius` | `12px` | Corner radius |
| `$badge-font-size` | `12px` | Text size |
| `$badge-font-weight` | `bold` | Text weight |
| `$badge-line-height` | `1.4` | Line height |

## Code boxes

| Variable | Default | Description |
|----------|---------|-------------|
| `$code-box-font-family` | `ui-monospace, SFMono-Regular, Menlo, Consolas, monospace` | Font. The monospace font of the system: SF Mono or Menlo on Apple, Consolas on Windows |
| `$code-box-font-size` | `24px` | Text size |
| `$code-box-font-weight` | `bold` | Text weight |
| `$code-box-line-height` | `1.4` | Line height |
| `$code-box-letter-spacing` | `2px` | Space between the characters of the code |
| `$code-box-color` | `$black` | Text color |
| `$code-box-small-font-size` | `16px` | Text size of `size="sm"` |
| `$code-box-small-font-weight` | `normal` | Text weight of `size="sm"` |
| `$code-box-small-letter-spacing` | `0` | Space between the characters of `size="sm"` |
| `$code-box-background-fade` | `90%` | How much the color of the theme is lightened for the background |
| `$code-box-border` | `none` | Border, such as `1px dashed #999999` for a coupon |
| `$code-box-radius` | `$global-radius` | Corner radius |
| `$code-box-padding` | `$global-padding` | Padding |

The space below a code box is not a variable. It is the `spacing` attribute of the component, because a height in the markup holds in every mail client.

## Data tables

| Variable | Default | Description |
|----------|---------|-------------|
| `$data-table-padding` | `8px 12px` | Space inside each cell |
| `$data-table-border` | `1px solid #e0e0e0` | Line under each row. `none` gives a table with no lines |
| `$data-table-header-background` | `$light-gray` | Background of the header row. `transparent` gives none |
| `$data-table-header-font-weight` | `bold` | Text weight of a `<th>` cell |
| `$data-table-stripe-background` | `#f9f9f9` | Background of every second row of a table with `striped` |

The space below a data table is the `spacing` attribute of the component.

## Dark Mode

Dark mode styles are included automatically when you override any of these variables. They cover blockquotes, alerts, cards, badges, code boxes and data tables too. The build pipeline injects `<meta name="color-scheme">` tags when dark mode styles are detected.

A callout, an alert or a code box with a color gets a dark background of that color: the color mixed into `$dark-container-background`, two parts in five. The text on it is `$dark-font-color`.

| Variable | Default | Description |
|----------|---------|-------------|
| `$dark-mode` | `true` | `false` leaves every dark mode rule out, for an email that has one look only |
| `$dark-mode-outlook` | `true` | `false` leaves out the copy of the dark rules for the dark mode of Outlook.com and the Outlook apps |
| `$dark-body-background` | `#1a1a1a` | Dark mode page background |
| `$dark-container-background` | `#2d2d2d` | Dark mode background of a container, a wrapper and a card that has a background |
| `$dark-font-color` | `#f0f0f0` | Dark mode text color |
| `$dark-muted-color` | `#a0a0a0` | Dark mode muted text color |
| `$dark-border-color` | `#444444` | Dark mode border color |
| `$dark-link-color` | `#5ab5f7` | Dark mode link color |

With the component styles only, the text around a component has the color of the email that holds it. A component that gets a dark background (container, wrapper, callout, alert, a card or a quote with a background) therefore sets the color of its own text to `$dark-font-color` and of its links to `$dark-link-color`, so the text can be read whatever that email does.

A button keeps the color of its text in dark mode: the rule `table.button a` sets it to `$button-color`. A hollow button gets `$dark-link-color`. A button whose text color comes from a class or a `style` of your own needs a dark rule of its own, or it gets `$button-color`.

In your own styles, keep `:not()` to one simple selector, such as `a:not(.plain)`. Gmail does not read `a:not(table.button a)` or `a:not(.a, .b)`. It then drops the whole `<style>` block, so the email loses its phone rules too.

### The dark mode of Outlook

Outlook.com and the Outlook apps for iOS, Android and macOS have a dark mode of their own, which can be on while the system is light. They change the colors of an email themselves and mark what they changed with the attributes `data-ogsc` (text color) and `data-ogsb` (background). The stylesheet has its dark rules a second time for these attributes, so the email gets the dark colors you chose and not the ones Outlook works out:

```css
@media screen {
  [data-ogsc] .container, [data-ogsb] .container { background: #2d2d2d !important; }
}
```

The attribute stands alone, before the selector. Outlook does not read an attribute that is joined to a class (`.container[data-ogsc]`). The rules are inside `@media screen`, because CSS inlining keeps only the rules that are inside an at-rule.

These rules add about 3 KB to the CSS that is left over. `--var dark-mode-outlook=false` leaves them out and keeps the other dark rules. With the component styles only, the copy does not repeat the text colors that a component sets for itself: Outlook has made that text light already.

When the email around your part has no dark look, turn the dark rules off: `--var dark-mode=false`, or `"variables": {"dark-mode": "false"}`.
