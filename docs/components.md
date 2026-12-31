---
raw: true
title: "Component Reference"
description: "Reference for all 31 Inky components — container, row, column, button, callout, card, hero, social, and more."
nav_group: "Features"
nav_order: 1
---

# Component Reference

Every Inky component transforms simple HTML into email-safe table markup. All layout tables include `role="presentation"` for accessibility.

The same reference is built into Inky: `inky components` lists every tag, `inky components <tag>` shows its attributes with an example, and `inky components --json` (or `components()` in a library) gives the list to a program.

Five of the tags are also standard HTML: `<button>`, `<menu>`, `<center>`, `<video>` and `<blockquote>`. Inky replaces them with its own markup. A plain `<hr>` is another name for [`<divider>`](#divider). To keep one of these as plain HTML, wrap it in [`<raw>`](#raw).

Some attributes take one of a few words. The words are the same on every component, and they are the words of [Yeti](https://www.foundationcss.com/yeti/), the Foundation framework for sites:

- A size is `xs`, `sm`, `md` or `lg`. `md` is the size of a component that names none.
- A color of the theme is `primary`, `secondary`, `success`, `warning` or `alert`. Each is a variable of the stylesheet, such as `$primary-color`.

`inky components --json` has the words of an attribute in `values`. `inky validate` reports another word as `unknown-value` and names the nearest one.

---

## Layout Components

### `<page>`

The table around the whole email. It is as wide as the window, it carries the background of the page (`$body-background`), and it puts its content in the center. Write it once, in the `<body>` of the email or of the layout, around everything but the `<preheader>`.

**Attributes:** `class`. Any other attribute, such as `dir`, is kept on the table.

```html
<body>
  <preheader>Your order has shipped.</preheader>
  <page>
    <container>
      <row>
        <column>Content</column>
      </row>
    </container>
  </page>
</body>
```

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" class="body">
  <tbody><tr><td class="center" align="center" valign="top">
    <center>
      <!-- the content, centered as inside <center> -->
    </center>
  </td></tr></tbody>
</table>
```

Before `<page>`, every layout wrote this table by hand. A layout that still has the table needs no change. A part of an email that another system wraps (a fragment) has no `<page>`: the page is the other system's.

---

### `<container>`

Centers content and sets the max width.

**Attributes:** `class`

```html
<container>Content here</container>
```

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" align="center" class="container">
  <tbody><tr><td>Content here</td></tr></tbody>
</table>
```

---

### `<row>`

Creates a horizontal row of columns.

**Attributes:**

<!-- attributes: row -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `class` | -- | Extra CSS classes, kept on the output. The class `collapse` removes the gutters between the columns. |
<!-- /attributes -->

A row has a gutter between its columns and one on its outside, left of the first column and right of the last. The variable `$global-gutter-outer` sets the outer one. With the [component styles](styles.md#component-styles-only) it is `0`, so the columns line up with the content around them.

Use `class="collapse"` when you need columns to touch edge-to-edge (e.g., side-by-side images with no gap):

```html
<row class="collapse">
  <column lg="6"><image src="left.jpg" alt="Left" width="290" /></column>
  <column lg="6"><image src="right.jpg" alt="Right" width="290" /></column>
</row>
```

```html
<row>
  <column lg="6">Left</column>
  <column lg="6">Right</column>
</row>
```

Output:

```html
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
```

---

### `<column>`

A grid column inside a `<row>`. Based on a 12-column grid (configurable).

**Attributes:**

<!-- attributes: column -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `sm` | `12` | Columns it spans on a small screen. v1 name: `small`. |
| `lg` | an equal share of the row | Columns it spans on a large screen. v1 name: `large`. |
| `valign` | `top` | Where the content is in a column that is shorter than the one beside it. Values: `top`, `middle`, `bottom`. |
| `no-expander` | -- | Leave out the expander cell of a full-width column (bare attribute). |
| `background` | -- | The address of a background image. |
| `bg-color` | -- | A background color. With an image, it shows where the image does not. |
| `bg-width` | -- | The width of the content of the column in pixels. With it, Outlook for Windows gets the background image as VML; without it, Outlook for Windows shows `bg-color`. |
| `class` | -- | Extra CSS classes, kept on the output. The class `large-offset-N` moves the column N grid columns to the right. |
<!-- /attributes -->

```html
<!-- Explicit sizing -->
<column sm="12" lg="4">One third</column>
<column sm="12" lg="8">Two thirds</column>

<!-- Full width, no expander -->
<column lg="12" no-expander>No expander</column>

<!-- Auto-sized (12 / number of siblings) -->
<row>
  <column>Half</column>
  <column>Half</column>
</row>
```

#### Column Offsets

Push a column to the right by a number of grid columns with the `large-offset-N` class:

```html
<row>
  <column lg="8" class="large-offset-2">Centered 8-column content</column>
</row>
```

The column starts 2 grid columns from the left. Offsets are a class, not an attribute: `offset="2"` does nothing. In a right-to-left email (see [Right to left](styles.md#right-to-left)) the column starts 2 grid columns from the right.

#### Column backgrounds

```html
<row>
  <column lg="6" background="https://example.com/texture.jpg" bg-color="#1d3557" bg-width="266">
    <p style="color: #ffffff;">Text on the image</p>
  </column>
  <column lg="6">Plain column</column>
</row>
```

The image is on the cell that holds the content of the column, so it does not run under the gutters. It covers the cell and is centered.

Outlook for Windows does not show a CSS background image. It needs the image as VML, and VML needs a width in pixels. Only the stylesheet knows the widths of the grid, so you give the width of the content of the column in `bg-width`: the width of the column without its gutters. With the default grid (580 pixels, 12 columns, a gutter of 16 pixels) a column is `580 / 12 × lg` wide, and its gutters take 24 pixels when it is the first or the last of its row, 16 when it is in the middle and 32 when it is alone:

| Column | `bg-width` |
|--------|-----------|
| `lg="12"`, alone in its row | `548` |
| `lg="6"`, first or last | `266` |
| `lg="4"`, first or last | `169` |
| `lg="4"`, in the middle | `177` |

A width that is too small leaves a strip of `bg-color` beside the image. A width that is too large makes Outlook widen the column, so round down. Without `bg-width`, Outlook for Windows shows `bg-color`.

Set `bg-color` to a color near the image. It is what a reader sees who has images turned off, so text that can be read on the image can be read then too.

---

### `<wrapper>`

Wraps content in a full-width background section. The wrapper expands to the full width of the email client viewport, while content inside remains bounded by the container width. This is the standard pattern for full-width headers, footers, and colored sections.

**Attributes:**

<!-- attributes: wrapper -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `background` | -- | The address of a background image. Outlook for Windows gets it as VML. |
| `bg-color` | -- | A background color. With an image, it shows where the image does not. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<wrapper class="header">Content</wrapper>
```

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" class="wrapper header" align="center">
  <tbody><tr><td class="wrapper-inner">Content</td></tr></tbody>
</table>
```

#### Full-width header/footer pattern

Use a wrapper around a container to get a full-width background with bounded content:

```html
<!-- Full-width dark header -->
<wrapper class="header" style="background-color: #2d2d2d;">
  <container>
    <row>
      <column lg="6">
        <image src="logo.png" alt="Logo" width="150" />
      </column>
      <column lg="6">
        <menu align="right">
          <item href="/about">About</item>
          <item href="/contact">Contact</item>
        </menu>
      </column>
    </row>
  </container>
</wrapper>

<!-- Email body -->
<container>
  <row>
    <column>Main content here</column>
  </row>
</container>

<!-- Full-width footer -->
<wrapper class="footer" style="background-color: #f3f3f3;">
  <container>
    <row>
      <column lg="12" align="center">
        <p>123 Main St, City, ST 12345</p>
        <menu align="center">
          <item href="/unsubscribe">Unsubscribe</item>
          <item href="/preferences">Preferences</item>
        </menu>
      </column>
    </row>
  </container>
</wrapper>
```

**Tip:** `bg-color` writes the color twice: as the CSS `background-color` and as the `bgcolor` attribute, for the clients that do not read the style. `<wrapper bg-color="#2d2d2d">` is the short form of the header above.

#### A band with a background image

```html
<wrapper background="https://example.com/band.jpg" bg-color="#1d3557">
  <container>
    <row>
      <column>
        <h1 style="color: #ffffff;">Summer sale</h1>
      </column>
    </row>
  </container>
</wrapper>
```

The image covers the band from edge to edge and is centered. The band is as high as its content. Every mail client but Outlook for Windows shows the CSS background. Outlook for Windows gets the same image as VML, as wide as the window.

Set `bg-color` to a color near the image. It is what a reader sees who has images turned off.

---

### `<block-grid>`

Equal-width item grid.

**Attributes:**

<!-- attributes: block-grid -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `up` | -- | The number of cells in a row. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<block-grid up="3">
  <td>Item 1</td>
  <td>Item 2</td>
  <td>Item 3</td>
</block-grid>
```

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" class="block-grid up-3">
  <tbody><tr>
    <td>Item 1</td>
    <td>Item 2</td>
    <td>Item 3</td>
  </tr></tbody>
</table>
```

---

## Content Components

### `<button>`

A bulletproof email button.

**Attributes:**

<!-- attributes: button -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `href` | -- | The address the button opens. |
| `target` | -- | The link target, such as `_blank`. |
| `size` | `md` | The size of the button. Values: `xs`, `sm`, `md`, `lg`. |
| `color` | -- | A color of the theme. Without it the button is primary. Values: `primary`, `secondary`, `success`, `warning`, `alert`. |
| `expand` | -- | Full width (bare attribute). |
| `hollow` | -- | Outline style (bare attribute). |
| `bulletproof` | -- | Add VML so that Outlook shows the shape and the color (bare attribute). |
| `bg-color` | `#006bbb` | Background color of a bulletproof button. |
| `text-color` | `#ffffff` | Text color of a bulletproof button. |
| `width` | `200` | Width in pixels of a bulletproof button. |
| `height` | `40` | Height in pixels of a bulletproof button. |
| `radius` | `0` | Corner radius in pixels of a bulletproof button in Outlook for Windows. The other clients take the variable `$button-radius`. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

**Round corners** are a setting of the theme, not of one button: every button of an email has the same corners. Set the variable `$button-radius`. The default is `0`, a square button.

```html
<style type="text/scss">
$button-radius: 4px;   // 500px gives a pill
</style>
```

A button has no `radius` or `rounded` flag. `inky validate` reports either one and names the variable.

**Sizes** had other names before: `tiny`, `small` and `large`. They still work, as `xs`, `sm` and `lg`.

```html
<button href="https://example.com">Click Me</button>

<button href="#" size="sm" color="alert" expand>
  Expanded Alert Button
</button>
```

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" class="button">
  <tbody><tr><td>
    <table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><td>
      <a href="https://example.com">Click Me</a>
    </td></tr></tbody></table>
  </td></tr></tbody>
</table>
```

#### Bulletproof Buttons (Outlook)

Outlook ignores CSS-styled buttons. Add the `bulletproof` attribute to generate VML `<v:roundrect>` fallbacks wrapped in MSO conditional comments:

```html
<button href="https://example.com" bulletproof>Get Started</button>

<!-- With custom styling -->
<button href="https://example.com" bulletproof
  bg-color="#e74c3c" text-color="#ffffff"
  width="250" height="50" radius="8">
  Sign Up Now
</button>
```

Outlook sees the VML button with correct colors and rounded corners. All other email clients see the standard CSS-styled button.

Outlook for Windows does not read `$button-radius`, so a bulletproof button takes its corners for Outlook from `radius`, in pixels. Give it the value of `$button-radius`. Without `radius`, the button is square in Outlook.

To enable bulletproof buttons for all buttons in your project, add to `inky.config.json`:

```json
{"bulletproof_buttons": true}
```

Or use the CLI flag:

```bash
inky build --bulletproof-buttons
```

---

### `<spacer>`

Vertical whitespace.

**Attributes:**

<!-- attributes: spacer -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `height` | `16` | Height in pixels. v1 name: `size`. |
| `sm` | -- | Height on a small screen. v1 name: `size-sm`. |
| `lg` | -- | Height on a large screen. v1 name: `size-lg`. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<spacer height="16"></spacer>
<spacer sm="10" lg="20"></spacer>
```

Output (simple):

```html
<table role="presentation" cellpadding="0" cellspacing="0" class="spacer">
  <tbody><tr><td height="16" style="font-size:16px;line-height:16px;">&nbsp;</td></tr></tbody>
</table>
```

Output (responsive): generates two tables -- one with `hide-for-large` and one with `show-for-large`.

---

### `<divider>`

A horizontal rule, with space above and below it.

**Attributes:**

<!-- attributes: divider -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `spacing` | `20` | The space above and below the line, in pixels. `0` gives the line alone. |
| `class` | -- | Extra CSS classes, kept on the output. The class `dotted` or `dashed` changes the line. |
<!-- /attributes -->

```html
<divider></divider>
```

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" width="100%" class="divider">
  <tbody>
    <tr><td class="divider-space" height="20" style="font-size:20px;line-height:20px;">&nbsp;</td></tr>
    <tr><th style="font-size:0;line-height:0;">&nbsp;</th></tr>
    <tr><td class="divider-space" height="20" style="font-size:20px;line-height:20px;">&nbsp;</td></tr>
  </tbody>
</table>
```

The space is a row with a height, written on the cell as `<spacer>` writes its own. A mail client keeps that height with any stylesheet and with none, which is not so for a margin. `<divider spacing="0">` gives the line alone, for a place that has its own `<spacer>` around the divider.

A plain `<hr>` is another name for `<divider>`. A mail body that comes from Markdown has `<hr>` for a line, and its author cannot write `<divider>`, so Inky builds the same divider from it. `<hr spacing="8">` and `<hr class="dashed">` work as on `<divider>`. To keep an `<hr>` as plain HTML, wrap it in [`<raw>`](#raw).

---

### `<callout>`

A highlighted content box.

**Attributes:**

<!-- attributes: callout -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `color` | -- | A color of the theme. Without it the callout is plain. Values: `primary`, `secondary`, `success`, `warning`, `alert`. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<callout color="primary">Important message here.</callout>
```

A callout is square. Give it round corners with the variable `$callout-radius`, and change its padding with `$callout-padding`, which takes one to four values as the CSS `padding` property. See the [callout variables](styles.md#callouts).

Output:

```html
<table role="presentation" cellpadding="0" cellspacing="0" class="callout">
  <tbody><tr>
    <th class="callout-inner primary">Important message here.</th>
    <th class="expander"></th>
  </tr></tbody>
</table>
```

---

### `<menu>` / `<item>`

Horizontal or vertical navigation menu.

**Menu attributes:**

<!-- attributes: menu -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `direction` | `horizontal` | `vertical` for a column of links. Values: `horizontal`, `vertical`. |
| `align` | -- | `center` to center the menu. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

**Item attributes:**

<!-- attributes: item -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `href` | -- | The address the link opens. |
| `target` | -- | The link target, such as `_blank`. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<menu align="center" direction="vertical">
  <item href="/about">About</item>
  <item href="/contact" target="_blank">Contact</item>
</menu>
```

---

### `<image>`

Responsive image with proper width handling for email clients.

**Attributes:**

<!-- attributes: image -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `src` | -- | The image address. |
| `alt` | -- | The text shown when the image is not. Every image needs one. |
| `width` | -- | Width in pixels. |
| `retina` | -- | Show at half the width, for an image made at double size (bare attribute). |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<image src="hero.jpg" alt="Hero banner" width="600">
<image src="logo.png" alt="Logo" width="400" retina>
```

The `retina` flag sets the `width` attribute to half the source value (e.g., `width="400"` with `retina` displays at 200px), so the full-resolution image is shown at half size on retina screens.

---

### `<raw>`

Prevents Inky from transforming the contents.

```html
<raw>
  <table><tr><td>This won't be touched by Inky</td></tr></table>
</raw>
```

The `<raw>` wrapper is stripped from the output. Use it also to keep a standard HTML tag that Inky would take over, such as a plain `<blockquote>` or `<video>`:

```html
<raw><blockquote>Left as written, with no Inky markup.</blockquote></raw>
```

Most template syntaxes (`{{ }}`, `<%= %>`, etc.) are auto-detected and don't need `<raw>`.

Content outside `<raw>` passes through Inky's HTML5 parser and gets re-serialized: entity escaping is normalized (a literal `&` becomes `&amp;`), attribute quotes are normalized to double quotes, tag/attribute names are lowercased, and invalid table markup is corrected per the HTML5 spec. `<raw>` is the escape hatch when content must survive byte-for-byte -- including `<image>` tags, and template merge tags sitting directly between table rows (see [Data Merging](data-merging.md#loops)).

---

## Media Components

### `<video>`

HTML5 video with poster fallback for email clients.

**Attributes:**

<!-- attributes: video -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `src` | -- | The address of the video file (mp4). |
| `poster` | -- | The address of the poster image. |
| `href` | the src | Where the poster links to. |
| `width` | `600` | Width in pixels. |
| `alt` | `Video` | Alt text of the poster image. |
<!-- /attributes -->

```html
<video src="movie.mp4" poster="poster.jpg" href="https://example.com/watch" width="600" alt="Watch now">
```

Apple Mail/iOS play the video natively. All other clients show the poster image linked to `href`.

---

### `<hero>`

Full-width background image section with VML fallback for Outlook.

**Attributes:**

<!-- attributes: hero -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `background` | -- | The address of the background image. |
| `bg-color` | -- | A background color. It shows where the image does not, and when images are turned off. |
| `width` | `600` | Width in pixels. |
| `height` | `400` | Height in pixels. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<hero background="hero.jpg" width="600" height="400">
  <h1>Welcome</h1>
  <p>Hero section with background image</p>
</hero>
```

Uses a CSS background for modern clients and VML `v:rect` for Outlook. The CSS has the image twice: in the `background` shorthand with its size, and in `background-image`, `background-size` and the other long properties after it. The Gmail apps read the size only from the shorthand for an account that is not Google's. Yahoo and AOL read it only from `background-size`.

For a background on a band from edge to edge, use `background` on a [`<wrapper>`](#wrapper). For one on a column, use `background` on a [`<column>`](#column).

---

## Social Components

### `<social>` / `<social-link>`

A row of social media icon links.

**`<social>` attributes:**

<!-- attributes: social -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `align` | `center` | The side the links are on. Values: `left`, `center`, `right`. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

**`<social-link>` attributes:**

<!-- attributes: social-link -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `platform` | -- | facebook, twitter, x, instagram, linkedin, youtube, github, tiktok, reddit, behance, pinterest, snapchat, threads, mastodon, bluesky, discord, whatsapp, telegram or dribbble. |
| `href` | `#` | The address of the profile. |
| `icon` | -- | The address of an icon image to show. |
| `color` | the color of the platform | The link color. |
<!-- /attributes -->

```html
<social align="center">
  <social-link platform="facebook" href="https://fb.com/mypage">Facebook</social-link>
  <social-link platform="twitter" href="https://twitter.com/me">Twitter</social-link>
  <social-link platform="instagram" href="https://ig.com/me" icon="custom-ig.png">IG</social-link>
</social>
```

If no label text is provided, the platform name is auto-capitalized.

#### Supported Platforms (19)

| Platform | Default Color | Platform | Default Color |
|----------|--------------|----------|--------------|
| `facebook` | `#3b5998` | `pinterest` | `#bd081c` |
| `twitter` | `#1da1f2` | `snapchat` | `#fffc00` |
| `x` | `#000000` | `threads` | `#000000` |
| `instagram` | `#e1306c` | `mastodon` | `#6364ff` |
| `linkedin` | `#0077b5` | `bluesky` | `#0085ff` |
| `youtube` | `#ff0000` | `discord` | `#5865f2` |
| `github` | `#333333` | `whatsapp` | `#25d366` |
| `tiktok` | `#000000` | `telegram` | `#0088cc` |
| `reddit` | `#ff4500` | `dribbble` | `#ea4c89` |
| `behance` | `#1769ff` | | |

---

## Cards and Content Components

### `<card>`

A card with optional image, title, and body.

**Attributes:**

<!-- attributes: card -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `image` | -- | The address of the image at the top. |
| `title` | -- | The title. |
| `href` | -- | The address the image links to. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<card image="photo.jpg" title="Card Title" href="https://example.com">
  Card body content goes here.
</card>
```

Output: a table with the class `card` and separate rows for the image (`card-image`), title (`card-title`), and body (`card-body`). The image is wrapped in a link when `href` is provided.

The border, padding and title size come from the stylesheet. Change them with the [card variables](styles.md#cards).

---

### `<alert>`

A notification/alert banner.

**Attributes:**

<!-- attributes: alert -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `type` | `primary` | What the notice is, as a color of the theme: primary for news, success for done, warning for careful, alert for wrong. Values: `primary`, `success`, `warning`, `alert`. |
| `color` | the color of the type | The background color. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

Each type is a color of the theme: `primary` is `$primary-color`, `success` is `$success-color`, `warning` is `$warning-color` and `alert` is `$alert-color`. The background is a light tint of that color, so an alert follows your theme. `info` and `error` are older names of `primary` and `alert`, and still work. Change the colors and spacing with the [alert variables](styles.md#alerts).

```html
<alert type="success">Operation completed!</alert>
<alert type="warning" color="#fff3cd">Custom color warning</alert>
```

Output:

```html
<table role="presentation" class="alert alert-warning" width="100%" cellpadding="0" cellspacing="0">
  <tbody>
    <tr><td class="alert-inner" style="background-color: #fff3cd;">Custom color warning</td></tr>
  </tbody>
</table>
```

---

### `<badge>`

An inline pill/label element.

**Attributes:**

<!-- attributes: badge -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `color` | `#333333` | The background color. Without it, the variable `$badge-background`. |
| `text-color` | `#fefefe` | The text color. Without it, the variable `$badge-color`. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<badge color="#e74c3c" text-color="#ffffff">New</badge>
<badge>Default</badge>
```

Output:

```html
<span class="badge" style="background-color: #e74c3c; color: #ffffff;">New</span>
<span class="badge">Default</span>
```

The shape and size come from the stylesheet. Change them with the [badge variables](styles.md#badges).

---

### `<code-box>`

A box for a code that the reader types or copies: a one-time code, a license key, a coupon.

**Attributes:**

<!-- attributes: code-box -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `align` | `center` | The side the code is on. Values: `left`, `center`, `right`. |
| `size` | -- | For a long value that the reader copies: a smaller font with no extra space between the characters. Value: `sm`. |
| `color` | `primary` | A color of the theme. The background is a light tint of it. Values: `primary`, `secondary`, `success`, `warning`, `alert`. |
| `spacing` | `16` | The space below the box, in pixels. `0` gives none. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

`size="small"` is an older name of `size="sm"` and still works.

```html
<code-box>482 913</code-box>
<code-box size="sm" align="left">TCMS-7F3K-92LD-XQ4P-88ZT</code-box>
<code-box color="success" spacing="0">SAVE20</code-box>
```

Output:

```html
<table role="presentation" class="code-box" width="100%" cellpadding="0" cellspacing="0">
  <tbody>
    <tr><td class="code-box-inner" align="center" style="text-align: center;">482 913</td></tr>
    <tr><td class="code-box-space" height="16" style="font-size:16px;line-height:16px;">&nbsp;</td></tr>
  </tbody>
</table>
```

The code is in a monospace font with space between its characters, so that `0` and `O`, or `1` and `l`, are easy to tell apart. A code that is too long for its line breaks after a hyphen of its own when it has one, and inside a group of characters only when there is no other place. It never gets a hyphen that is not in the code, because the reader would type it. The space around the code in the template is left out of the box. In dark mode the box gets a dark tint and light text.

There are two looks. The default is for a short code that the reader reads and types, such as a one-time code: large, bold and spaced. `size="sm"` is for a long value that the reader copies, such as a license key or a DNS record: the size of body text, so that it fits on one line of a phone more often. A small value that is still too long fills each line and breaks at any character, because nobody reads it. An email can have both.

The font, the size and the colors come from the stylesheet. Change them with the [code box variables](styles.md#code-boxes). For a coupon with a dashed border, set `$code-box-border` to `1px dashed #999999`.

With [data merging](data-merging.md), the code is a value: `<code-box>{{ code }}</code-box>`.

---

### `<data-table>`

A table that is a table: the lines of an order, a list of records, a comparison. Write the rows and cells as HTML.

**Attributes:**

<!-- attributes: data-table -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `striped` | -- | A background on every second row (bare attribute). |
| `spacing` | `16` | The space below the table, in pixels. `0` gives none. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<data-table striped>
  <thead>
    <tr><th>Item</th><th class="text-right">Price</th></tr>
  </thead>
  <tbody>
    <tr><td>Widget</td><td class="text-right">$8.00</td></tr>
    <tr><td>Shipping</td><td class="text-right">$4.50</td></tr>
    <tr><th>Total</th><th class="text-right">$12.50</th></tr>
  </tbody>
</data-table>
```

Output:

```html
<table width="100%" cellpadding="0" cellspacing="0" class="data-table striped">
  <thead>
    <tr><th>Item</th><th class="text-right">Price</th></tr>
  </thead>
  <tbody>
    <tr><td>Widget</td><td class="text-right">$8.00</td></tr>
    <tr><td>Shipping</td><td class="text-right">$4.50</td></tr>
    <tr><th>Total</th><th class="text-right">$12.50</th></tr>
  </tbody>
</table>
<table role="presentation" cellpadding="0" cellspacing="0" class="spacer" aria-hidden="true">
  <tbody><tr><td height="16" style="font-size:16px;line-height:16px;">&nbsp;</td></tr></tbody>
</table>
```

Use it for data, not for layout. For layout there are `<row>` and `<column>`. The tables that Inky writes for layout have `role="presentation"`, so a screen reader skips them. A data table does not have it: a screen reader reads it as a table and names the header of each cell. Put the column headers in `<th>` cells in a `<thead>`.

The look comes from the stylesheet: padding in each cell, a line under each row, a background and bold text for the header row. `<th>` in the body is a bold cell, for a row header or a total. Change the look with the [data table variables](styles.md#data-tables).

- **Alignment:** a cell starts on the left. Put `text-right` or `text-center` on a cell for a column of numbers.
- **Column width:** the table fills the width it is in, and the mail client sizes the columns by their content. Set a width on a header cell (`<th width="80">`) when you need one.
- **Other tags:** `colspan`, `rowspan` and every other attribute of a row or a cell stay as written. A component in a cell, such as a `<button>`, is built as anywhere else.
- **Phones:** a table does not stack. Keep it to three or four short columns, so that it fits a phone.
- **Dark mode:** the lines, the header and the stripes get dark colors.
- **Plain text:** the plain text version has one line for each row, with ` | ` between the cells.

A table that comes from Markdown or from an editor is a plain `<table>`. Inky does not style it, because older emails use plain tables for layout. Put it inside the component to give it the look: `<data-table><table>...</table></data-table>` builds one table, not two.

---

### `<accordion>` / `<accordion-item>`

Collapsible content sections.

**`<accordion>` attributes:** `class`

**`<accordion-item>` attributes:**

<!-- attributes: accordion-item -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `title` | `Untitled` | The title of the section. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<accordion>
  <accordion-item title="Section 1">
    Content for section 1.
  </accordion-item>
  <accordion-item title="Section 2">
    Content for section 2.
  </accordion-item>
</accordion>
```

Each item renders as a table row with a title bar and content area.

---

### `<blockquote>`

A quotation with a rule on its left and an optional author line.

`<blockquote>` is also a standard HTML tag. Inky takes it over; wrap a plain one in [`<raw>`](#raw).

**Attributes:**

<!-- attributes: blockquote -->
| Attribute | Default | Description |
|-----------|---------|-------------|
| `author` | -- | The name shown under the quote. |
| `cite` | -- | The address of the source: it makes the author a link. A `cite` that is not an address is used as the author. |
| `color` | `#cacaca` | The color of the rule. Without it, the color in the variable `$blockquote-border`. |
| `background` | -- | A background color; the quote then gets padding on every side. |
| `class` | -- | Extra CSS classes, kept on the output. |
<!-- /attributes -->

```html
<blockquote author="Jane Doe" cite="https://example.com/post" color="#3498db">
  This is a quoted passage.
</blockquote>
```

Output:

```html
<table role="presentation" class="blockquote" width="100%" cellpadding="0" cellspacing="0" style="border-color: #3498db;">
  <tbody>
    <tr><td class="blockquote-inner">This is a quoted passage.</td></tr>
    <tr><td class="blockquote-cite">&mdash; <a href="https://example.com/post">Jane Doe</a></td></tr>
  </tbody>
</table>
```

The text is upright by default. Set `$blockquote-font-style: italic` for an italic quote, and see the other [blockquote variables](styles.md#blockquotes) for the rule, padding and author line. The last paragraph of a quote has no bottom margin.

---

## Conditional Components

### `<outlook>`

Content that only renders in Microsoft Outlook (mso).

```html
<outlook>
  <table width="600"><tr><td>Outlook-only fallback</td></tr></table>
</outlook>
```

Output:

```html
<!--[if mso]>
<table width="600"><tr><td>Outlook-only fallback</td></tr></table>
<![endif]-->
```

---

### `<not-outlook>`

Content that renders everywhere *except* Outlook.

```html
<not-outlook>
  <div style="max-width: 600px;">Modern layout</div>
</not-outlook>
```

Output:

```html
<!--[if !mso]><!-->
<div style="max-width: 600px;">Modern layout</div>
<!--<![endif]-->
```

---

### `<preheader>`

The preview line an inbox shows next to the subject. It is hidden in the email itself.

```html
<preheader>Check out our latest sale!</preheader>
```

- Put it anywhere in the template. Inky moves it to the start of the `<body>`, where an email client looks for it.
- It holds plain text. Tags inside it are removed.
- Only the first one is used.
- `<preview>` is another name for the same tag.

Output: a hidden `<div class="preheader">` with the text, followed by a second hidden `<div>` of invisible padding. The padding fills the rest of the preview line, so the first words of the email body do not show after your text.
