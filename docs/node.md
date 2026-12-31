---
raw: true
title: "Inky with Node.js"
description: "How to send email from a Node.js app with Inky: one theme, one layout, a body for each email, data for each send, and HTML with a plain text part."
nav_group: "How To"
nav_order: 2
---

# Inky with Node.js

This page shows how to add Inky to a Node.js app. At the end you have:

- one **theme**: the colors and fonts of every email
- one **layout**: the page around every email, with your header and footer
- one small file for each **email**, with only the content of that email
- a `EmailRenderer` class that turns an email and its data into HTML and plain text
- a send through Nodemailer

The layout, the theme and the emails are Inky files. Your JavaScript code gives the data and sends the result.

The app of this page is in [inky-example-node](https://github.com/foundation/inky-example-node), in `examples/11-howto-app`. You can run it, and the ten other examples there.

For every function of the package, see [Language Bindings](bindings.md#nodejs).

## Install

```bash
npm install @foundation/inky@beta
```

Inky 2 is in beta. npm keeps the newest beta under the tag `beta`, so `@beta` always installs it. Until 2.0 is final, a plain `npm install @foundation/inky` installs the newest beta too.

The package is `@foundation/inky`, with the scope. The package `inky` without the scope is Inky 1.

The package has the Inky engine as one WebAssembly file, with a small JavaScript wrapper and the TypeScript types. It has no dependencies and no install script, so there is nothing to compile.

Check that it runs:

```bash
node -e 'console.log(require("@foundation/inky").version())'
```

### WebAssembly, modules and TypeScript

The engine runs inside Node.js. There is no extension to turn on and no setting to change on a server.

**One package for every system.** The package has no native code. npm installs the same files on macOS, Linux and Windows.

**ES modules and CommonJS.** Both work. In an ES module:

```js
import inky from "@foundation/inky";
import { build, version } from "@foundation/inky";
```

In a CommonJS file:

```js
const inky = require("@foundation/inky");
```

This page uses ES modules: files with `import`, in a project whose `package.json` has `"type": "module"`.

**Node.js version.** The code on this page is tested with Node.js 20, 22, 24 and 26. It uses `import.meta.dirname` for the folder of a file, which needs Node.js 20.11 or newer. Bun and Deno run the package too.

**TypeScript.** The types are in the package. `BuildOptions`, `BuildResult` and `BuildError` are the ones you use most:

```ts
import inky from "@foundation/inky";
import type { BuildOptions, BuildResult } from "@foundation/inky";
```

With the types, a misspelled option is an error when you compile.

**Bundlers.** The package reads the engine file `inky_bg.wasm` from its own folder when it loads. If you bundle your server code into one file, keep the package out of the bundle. With esbuild that is `--packages=external` or `--external:@foundation/inky`. A bundle with the package inside stops at startup with `Inky WASM module not found`.

## The email files

Keep all email files in one folder of your app. This page uses `emails/`:

```
emails/
├── inky.config.json
├── data/
│   ├── welcome.json          sample data, for the preview
│   └── receipt.json
└── src/
    ├── emails/
    │   ├── welcome.inky      one file for each email
    │   └── receipt.inky
    ├── layouts/
    │   └── default.html      the page around every email
    ├── partials/
    │   ├── header.inky
    │   └── footer.inky
    └── styles/
        └── theme.scss        the look of every email
```

This is the folder that `inky init` makes. If you have the [command line tool](cli.md), `inky init emails` creates it with a starter email. You do not need the tool to send email, but it gives you a live preview of the same files (see [Preview and check](#preview-and-check)). The npm package does not install the tool.

**One rule for paths.** Every path in a template is relative to the folder you give to `build` as `basePath`. In this setup that folder is `emails/src/emails`. So the layout is `../layouts/default.html` in every file, also in a partial that sits in another folder.

## The theme

`emails/src/styles/theme.scss` sets the look. Each line sets one variable of Inky's stylesheet:

```scss
$primary-color: #6f4e37;
$body-background: #f7f3ee;
$body-font-family: Georgia, 'Times New Roman', serif;
$button-radius: 6px;
```

The buttons, links, callouts and every other component follow these values. You write no CSS for them. [Style Reference](styles.md) lists every variable.

## The layout

`emails/src/layouts/default.html` is the page around every email. `<yield>` is where the content of an email goes.

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta http-equiv="Content-Type" content="text/html; charset=utf-8">
  <meta name="viewport" content="width=device-width">
  <meta name="color-scheme" content="light dark">
  <meta name="supported-color-schemes" content="light dark">
  <title>$title|Northwind Coffee$</title>
  <link rel="stylesheet" href="../styles/theme.scss">
</head>
<body>
  <preheader>$preheader|$</preheader>
  <page>
    <include src="../partials/header.inky">
    <container>
      <yield>
    </container>
    <include src="../partials/footer.inky">
  </page>
</body>
</html>
```

- `$title|Northwind Coffee$` is a value that each email sets. The text after `|` is used when an email does not set it.
- `<preheader>` is the preview text that an inbox shows beside the subject.
- `<page>` is the table around the whole email. `<container>` sets the width of the content.
- The `<link>` loads the theme. Inky compiles it and writes the styles onto the tags. No mail client sees the link.

`emails/src/partials/header.inky`:

```html
<container>
  <spacer height="24"></spacer>
  <row>
    <column>
      <img src="https://northwindcoffee.example/logo.png" alt="Northwind Coffee" width="160">
    </column>
  </row>
</container>
```

`emails/src/partials/footer.inky`:

```html
<container>
  <row>
    <column>
      <p class="text-center"><small>Northwind Coffee Co., 118 Roast St, Seattle, WA 98101<br>
      <a href="{{ unsubscribe_url }}">Unsubscribe</a></small></p>
    </column>
  </row>
</container>
```

## An email

An email names its layout in the first line, and then has only its own content. `emails/src/emails/welcome.inky`:

```html
<layout src="../layouts/default.html" title="Welcome to Northwind Coffee" preheader="Confirm your email and we roast your first bag.">
<row>
  <column>
    <h1>Welcome, {{ customer.name }}!</h1>
    <p>Your {{ plan }} subscription is confirmed. We roast your first bag this week.</p>
    <button href="{{ confirm_url }}">Confirm my email</button>
    <p>Questions? Reply to this email. A person on the roasting team reads every one.</p>
  </column>
</row>
```

The attributes of `<layout>` fill the `$title$` and `$preheader$` places of the layout. The `{{ ... }}` tags are filled from the data that your JavaScript code gives.

The content starts with a `<row>` and has no `<container>`, because the layout has the container. [Component Reference](components.md) has every tag.

## Build an email

One call builds an email:

```js
import { readFileSync } from "node:fs";
import path from "node:path";
import inky from "@foundation/inky";

const emailsDir = path.join(import.meta.dirname, "emails/src/emails");

const result = inky.build(readFileSync(path.join(emailsDir, "welcome.inky"), "utf8"), {
  basePath: emailsDir,
  data: {
    customer: { name: "Priya Patel" },
    plan: "Monthly",
    confirm_url: "https://northwindcoffee.example/confirm/abc123",
    unsubscribe_url: "https://northwindcoffee.example/unsubscribe/abc123",
  },
  plain_text: true,
});

result.html;      // the email, ready to send
result.text;      // the plain text part
result.warnings;  // notes from the build, as a list of strings
```

The arguments are the template as a string and one object of options. `basePath` is the folder that the paths of the template are relative to. Give it as an absolute path, because a relative one starts at the folder where the process started.

`build` reads the layout and the partials, fills in the data, compiles the theme, turns the Inky tags into tables and writes the styles onto the tags. The result is the same, byte for byte, as `inky build` gives for the same files.

`build` is synchronous. It returns the result and not a promise, so there is no `await`.

## A renderer for your app

Put the call in one class, so the rest of the app does not know about folders and options. `src/mail/email-renderer.js`:

```js
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import inky from "@foundation/inky";

/**
 * Builds the emails of the app. One instance for the whole app.
 */
export class EmailRenderer {
  #emailsDir;
  #variables;

  /**
   * @param {string} emailsDir the folder with the .inky files (emails/src/emails)
   * @param {Record<string, string>} [variables] theme values from your settings, such as a brand color
   */
  constructor(emailsDir, variables = {}) {
    this.#emailsDir = emailsDir;
    this.#variables = variables;
  }

  /**
   * An email that is a file: render("receipt", {...}) builds receipt.inky.
   *
   * @param {string} name
   * @param {Record<string, unknown>} [data]
   */
  render(name, data = {}) {
    const file = path.join(this.#emailsDir, `${name}.inky`);
    if (!existsSync(file)) {
      throw new Error(`There is no email named '${name}'.`);
    }

    return this.#build(readFileSync(file, "utf8"), data);
  }

  /**
   * An email whose body is a string, such as text from your database.
   *
   * @param {string} body
   * @param {string} title
   * @param {Record<string, unknown>} [data]
   */
  renderBody(body, title, data = {}) {
    const layout = `<layout src="../layouts/default.html" title="${escapeAttribute(title)}">`;

    return this.#build(`${layout}\n${body}`, data);
  }

  #build(source, data) {
    const result = inky.build(source, {
      basePath: this.#emailsDir,
      data,
      variables: this.#variables,
      plain_text: true,
    });

    for (const warning of result.warnings) {
      console.warn(`Inky: ${warning}`);
    }

    return result;
  }
}

/** Makes a string safe inside a double-quoted HTML attribute. */
function escapeAttribute(value) {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll('"', "&quot;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}
```

Three things in `#build()` are on purpose:

- **`data` is always there, also when it is empty.** Inky fills in the `{{ ... }}` tags only when the options have `data`. Without the option the tags stay in the email as text. That is right when another system fills them in later, and wrong here. An empty object counts as data. `null` and `undefined` do not.
- **`plain_text: true`.** Every email gets a plain text part. Spam filters expect one, and some readers choose it.
- **The warnings go to the log.** A warning does not stop an email. It tells you about a mistake that Inky worked around, such as a misspelled variable in the theme file, a stylesheet that it cannot read or an option it does not know.

Use it like this:

```js
import path from "node:path";
import { EmailRenderer } from "./src/mail/email-renderer.js";

const renderer = new EmailRenderer(path.join(import.meta.dirname, "emails/src/emails"));

const result = renderer.render("welcome", {
  customer: { name: "Priya Patel" },
  plan: "Monthly",
  confirm_url: "https://northwindcoffee.example/confirm/abc123",
  unsubscribe_url: "https://northwindcoffee.example/unsubscribe/abc123",
});
```

Make one `EmailRenderer` when the app starts, in a module of its own, and import it where you send email.

## Data

The data is a plain JavaScript object. A template reads it with `{{ ... }}`, `{% if %}` and `{% for %}`. The syntax is the one of Twig and Jinja. [Data Merging](data-merging.md) has all of it.

`emails/src/emails/receipt.inky` has a loop and a condition:

```html
<layout src="../layouts/default.html" title="Your receipt for order {{ order.number }}" preheader="Order {{ order.number }}: {{ order.total }}">
<row>
  <column>
    <h1>Thanks for your order, {{ customer.name }}</h1>
    <p>Order {{ order.number }} is on its way.</p>
    <data-table>
      <thead>
        <tr><th>Item</th><th class="text-right">Qty</th><th class="text-right">Price</th></tr>
      </thead>
      <tbody>
        {% for item in order.items %}
        <tr><td>{{ item.name }}</td><td class="text-right">{{ item.qty }}</td><td class="text-right">{{ item.price }}</td></tr>
        {% endfor %}
        <tr><td colspan="2" class="text-right"><strong>Total</strong></td><td class="text-right"><strong>{{ order.total }}</strong></td></tr>
      </tbody>
    </data-table>
    {% if order.tracking_url %}
    <button href="{{ order.tracking_url }}">Track the parcel</button>
    {% endif %}
  </column>
</row>
```

```js
const result = renderer.render("receipt", {
  customer: { name: "Priya Patel" },
  order: {
    number: "NW-20931",
    total: "$50.50",
    tracking_url: "https://northwindcoffee.example/track/NW-20931",
    items: [
      { name: "Sumatra Mandheling, 12 oz", qty: 2, price: "$32.00" },
      { name: "Kenya AA, 12 oz", qty: 1, price: "$18.50" },
    ],
  },
  unsubscribe_url: "https://northwindcoffee.example/unsubscribe/abc123",
});
```

What to know about data:

- **Values are escaped.** `{{ customer.name }}` is safe for a name that a person typed. A name such as `<b>Ada` shows as text and adds no markup. Use `{{ value | safe }}` only for HTML that your own code made.
- **Format in JavaScript.** Give money, dates and numbers as finished strings (`"$50.50"`). The template then needs no logic for them.
- **The data goes to the engine as JSON.** A `Date` arrives as a string such as `2026-12-31T09:30:00.000Z`, and the number `50.50` prints as `50.5`. A `Map`, a getter of a class and a value that is `undefined` do not arrive. A `BigInt` throws a `TypeError`. This is one more reason to format first.
- **The layout attributes take data too.** The title of the receipt above has the order number in it.
- **A missing value prints nothing.** `{{ plan }}` is empty when the data has no `plan`.
- **A value that is `null` prints the word `None`.** A database gives `null` for an empty column. Leave such a key out of the data, or write `{{ customer.phone or '' }}` in the template.
- **A missing parent stops the build.** `{{ customer.name }}` when the data has no `customer` throws an `Error`, and the message has `undefined value` in it. Give every email all of its top level keys, or guard the part: `{% if customer %}...{% endif %}`.

## Send the email

Inky builds the email. Your mail library sends it. With [Nodemailer](https://nodemailer.com/):

```bash
npm install nodemailer
```

```js
import nodemailer from "nodemailer";

const transporter = nodemailer.createTransport(process.env.SMTP_URL);

const result = renderer.render("receipt", data);

await transporter.sendMail({
  from: "Northwind Coffee <orders@northwindcoffee.example>",
  to: "priya@example.com",
  subject: "Your receipt for order NW-20931",
  html: result.html,
  text: result.text,
});
```

`SMTP_URL` is the address of your mail server, for example:

```
smtp://user:password@smtp.example.com:587
```

Give both `html` and `text`. Nodemailer then sends one message with two parts, and each mail client shows the part it can.

With another library, or with the API of a mail service, the two values go to the same two places: the HTML body and the text body.

In a test, `nodemailer.createTransport({ jsonTransport: true })` makes a transporter that sends nothing. `sendMail` then gives the message back as JSON in `info.message`.

### The subject from the template

The subject above is written in JavaScript, and the title of the email is written in the template. To write the text once, read the subject from the built email:

```js
function subjectOf(html) {
  const title = html.match(/<title>(.*?)<\/title>/s)?.[1] ?? "";

  return title
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&nbsp;", "\u00a0")
    .replaceAll("&amp;", "&");
}

const subject = subjectOf(result.html);
```

Inky writes four characters of a title as entities: `&`, `<`, `>` and the non-breaking space. The function turns them back.

The `title` attribute of the `<layout>` tag is then the subject line, and it can use the data: `title="Your receipt for order {{ order.number }}"`.

## A theme value from your settings

Some values of the theme belong to the app and not to a file: a brand color that an admin picks, or a color for each customer of a product with many tenants. Pass them as `variables`:

```js
const renderer = new EmailRenderer(
  path.join(import.meta.dirname, "emails/src/emails"),
  { "primary-color": settings.brandColor },   // "#0f766e"
);
```

A name is the name of the variable without the `$`. `inky.variables()` lists them all.

**The theme file wins over `variables`.** A variable that `theme.scss` sets keeps the value of the file. To let a setting change it, mark the value in the file as a default:

```scss
$primary-color: #6f4e37 !default;
```

The file now gives the color for an app that has no setting, and `variables` changes it for one that has.

A value in `variables` is safe to take from a settings screen. Inky accepts one plain CSS value, such as a color, a size or a font list, and refuses anything that could add CSS of its own. It also refuses a name that the stylesheet does not have. A refused value or name stops the build with a message that starts with `SCSS compilation failed:`. So check a setting when a person saves it: build one email with it, and see that the build does not throw.

## An email that is not a file

Some emails have a body that a person writes in your app: a newsletter in an admin screen, or a template that each customer edits. The body is then a string in your database. `renderBody()` of the class above puts the layout around it:

```js
const result = renderer.renderBody(
  campaign.body,              // "<row><column><h1>Hi {{ first_name }}</h1>...</column></row>"
  campaign.subject,
  { first_name: subscriber.firstName, unsubscribe_url: unsubscribeUrl },
);
```

The body can use every Inky component and the same data tags. It gets the theme and the layout of every other email.

**Build only a body that you trust with `basePath`.** A template can name any file that the Node.js process can read, for example `<include src="/etc/passwd">`. A body from your own staff is fine. Do not build a body from a visitor or an unknown user this way.

### A body from a user

For a body from a person that you do not know, give Inky its files from memory. With `files` in place of `basePath`, a template reads the entries of that object and no file on the disk:

```js
// The only files that a body can read. Read them once, when the app starts.
const files = {};
for (const name of [
  "../layouts/default.html",
  "../partials/header.inky",
  "../partials/footer.inky",
  "../styles/theme.scss",
]) {
  files[name] = readFileSync(path.join(emailsDir, name), "utf8");
}

// The layout line and the body, as in renderBody().
const source = `<layout src="../layouts/default.html" title="Autumn roast">\n${body}`;

const result = inky.build(source, { files, data, plain_text: true });
```

A key of `files` is the path as the templates write it. The result is the same email as the build from the folder. An `<include src="/etc/passwd">` in the body now stops the build with `Failed to include '/etc/passwd': there is no file with that name`.

Give `basePath` or `files`, not both. `build` throws a `TypeError` for both.

Two more rules for a body from a user:

- **Pass only the data that the user may see.** A tag in the body can print every value of the data.
- **A body can hold loops, and a loop takes time.** A loop in a loop in a loop can keep one build busy for seconds, and Node.js does nothing else in that time. If the body needs no data tags, leave `data` out. Inky then does not run the tags.

### A part of an email

If another system has the layout and Inky makes only a part of the email, build a fragment. The result has no `<html>`, `<head>` or `<body>`, and it has the styles of the components only, so the text around it keeps its look:

```js
const result = inky.build(body, {
  fragment: true,
  framework_css: "components",
});
```

See [Building a part of an email](bindings.md#build-pipeline).

## With Nunjucks, Handlebars or EJS

Your app may already make its HTML with a template engine, and you may want the same for email: your filters, your translations, your URL helpers.

Do it in this order: **your template engine first, then Inky**. Render the email to a string of HTML with Inky tags, and build that string. With [Nunjucks](https://mozilla.github.io/nunjucks/):

```js
import nunjucks from "nunjucks";

const templates = nunjucks.configure(emailsDir, { autoescape: true });

const source = templates.render("receipt.inky", data);   // Nunjucks fills in the data

const result = inky.build(source, { basePath: emailsDir, plain_text: true });
```

The email file is the same as before, now as a template of your engine. Nunjucks reads the same `{{ ... }}`, `{% if %}` and `{% for %}` tags, so `receipt.inky` needs only the change of rule 2. The layout, the partials and the theme stay Inky files, and `build` reads them as before.

Three rules make this work:

1. **Pass no `data` to Inky.** Your engine has filled in the values. If Inky reads the result a second time, a name that a person typed as `{{ something }}` is read as a tag.
2. **Give the layout its values as attributes.** The layout and the partials are not templates of your engine, so a `{{ ... }}` tag in them is not filled. Pass each value on the `<layout>` tag, where your engine fills it:

   ```html
   <layout src="../layouts/default.html" title="Your receipt for order {{ order.number }}" unsubscribe_url="{{ unsubscribe_url }}">
   ```

   The layout hands it to the partial, and the partial uses it as `$unsubscribe_url$`:

   ```html
   <include src="../partials/footer.inky" unsubscribe_url="$unsubscribe_url$">
   ```

   ```html
   <a href="$unsubscribe_url$">Unsubscribe</a>
   ```

3. **Do not turn the order around.** If Inky builds first and your engine fills in the data after, the HTML parser moves a `{% for %}` that is around the rows of a table out of the table, and the email breaks. There is one way to build first, for an email that goes to many people with the same layout: the loop goes in `<raw>` and the build runs with `inline_css: false`, so the styles stay in a `<style>` block and are not written onto the tags. Example 10 of [inky-example-node](https://github.com/foundation/inky-example-node) shows it with Nunjucks, with both orders timed.

With these rules the result is the same, byte for byte, as the build with Inky's own data.

Keep the escaping of your engine on (`autoescape: true` in Nunjucks). Inky does not escape a value that it did not fill in.

The same order and the same rules work with Handlebars and EJS. The email file is then in the syntax of that engine: `{{#each order.items}}` in Handlebars, `<% for (const item of order.items) { %>` in EJS.

## Preview and check

The folder is an Inky project, so the [command line tool](cli.md) works on the same files that your app sends.

**Preview while you write.** In the `emails` folder:

```bash
inky serve
```

This opens a preview that reloads when you save a file. It fills the templates from the sample data in `data/`: `data/receipt.json` goes with `receipt.inky`. Keep one sample file for each email, with the same keys that your JavaScript code gives.

`emails/inky.config.json` tells the tool where the files are:

```json
{
  "src": "src/emails",
  "dist": "dist",
  "data": "data",
  "plain_text": true
}
```

**Check in CI.** The validator finds a missing `alt`, a button with no link, CSS that mail clients do not support, and more:

```bash
inky validate src/emails --strict
```

It exits with 1 when it finds something, so a pipeline stops. Without `--strict`, only errors fail and warnings pass.

**Test that every email builds.** A test that builds each email with its sample data finds a broken template before a customer does. With the test runner of Node.js, in `test/emails.test.js`:

```js
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { EmailRenderer } from "../src/mail/email-renderer.js";

const root = path.join(import.meta.dirname, "../emails");
const renderer = new EmailRenderer(path.join(root, "src/emails"));

for (const file of readdirSync(path.join(root, "src/emails"))) {
  if (!file.endsWith(".inky")) continue;
  const name = path.basename(file, ".inky");

  test(`${name} builds`, () => {
    const data = JSON.parse(readFileSync(path.join(root, `data/${name}.json`), "utf8"));

    const result = renderer.render(name, data);

    assert.deepEqual(result.warnings, []);
    assert.ok(!result.html.includes("{{"));
    assert.notEqual(result.text, "");
  });
}
```

Run it with:

```bash
node --test
```

## When a build fails

`inky.build` throws an `Error` when it cannot make the email. The message starts with what is wrong:

- `Failed to load layout`: the layout file is not there. The message has the path that Inky looked at.
- `Failed to include`: a partial is not there.
- `SCSS compilation failed`: an error in the theme or in a Sass block, with the line. Also a name or a value in `variables` that Inky does not accept.
- `Template merge failed`: an error in a data tag, or a missing parent.

The package has no error class of its own, so there is nothing to test with `instanceof`. The error of a failed build has one more property, `warnings`: the notes that Inky collected before the failure. In TypeScript its type is `BuildError`.

Decide what your app does then. For most emails the right thing is to stop and report: the job fails, your error tracker tells you, and the queue tries again after the fix.

```js
let result;
try {
  result = renderer.render("receipt", data);
} catch (error) {
  console.error("The receipt email did not build.", {
    reason: error.message,
    warnings: error.warnings,
  });

  throw error;
}
```

For an email that must go out, such as a password reset, send a plain text message when the build fails. A short text email that arrives is better than a styled one that does not.

The engine loads when your code imports the package. So an app that imports its mail module when it starts learns at startup that Inky cannot run: the import throws. See [Bundlers](#webassembly-modules-and-typescript) for the usual cause.

## Speed and size

A build is fast. The receipt on this page builds in about 5 milliseconds on a current laptop, so you can build an email for each recipient and need no cache. The first build in a new process takes longer, about 100 milliseconds.

`build` is synchronous, so Node.js does nothing else while it runs. That is fine for one email in a request or in a job. For a large batch, build in a queue worker or in a worker thread, so the web server stays free.

Gmail cuts an email off at 102 KB. An email from this page is about 25 KB to 30 KB. If yours gets large, `trim_css: true` leaves out the styles of the components that the email does not use. It takes the welcome email from 25 KB to 15 KB.

## Where to go next

- [Component Reference](components.md): every tag with its attributes
- [Style Reference](styles.md): every variable of the theme
- [Data Merging](data-merging.md): the template syntax
- [Language Bindings](bindings.md#nodejs): every function of the Node.js package
- [Email Client Compatibility](compatibility.md): what works in which mail client
- [inky-example-node](https://github.com/foundation/inky-example-node): eleven runnable examples. `examples/11-howto-app` is the app of this page.
