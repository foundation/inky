---
raw: true
title: "Inky with Python"
description: "How to send email from a Python app with Inky: one theme, one layout, a body for each email, data for each send, and HTML with a plain text part."
nav_group: "How To"
nav_order: 4
---

# Inky with Python

This page shows how to add Inky to a Python app. At the end you have:

- one **theme**: the colors and fonts of every email
- one **layout**: the page around every email, with your header and footer
- one small file for each **email**, with only the content of that email
- an `EmailRenderer` class that turns an email and its data into HTML and plain text
- a send with `smtplib` from the standard library

The layout, the theme and the emails are Inky files. Your Python code gives the data and sends the result.

The app of this page is in [inky-example-python](https://github.com/foundation/inky-example-python), in `examples/11-howto-app`. You can run it, and the ten other examples there.

For every function of the package, see [Language Bindings](bindings.md#python).

## Install

```bash
pip install inky-email
```

Inky 2 is in beta, and every version of the package on PyPI is a beta. pip installs the newest beta when a package has no stable version, so the command needs no `--pre`. To pin the version in a requirements file, write it the way PyPI does: `inky-email==2.0.0b14`.

The package is named `inky-email`, and you import it as `inky`. The package named `inky` on PyPI is another project, the Inky pHAT driver from Pimoroni. It installs a module named `inky` too, so do not install both.

The package needs Python 3.8 or newer and no other packages. It is Python code only. The Inky engine is a native library named `libinky`, and the package does not include it. You add it in a second step.

### The Inky library

Each [release of Inky](https://github.com/foundation/inky/releases) on GitHub has the library for these systems:

- macOS, Apple silicon: `libinky-aarch64-apple-darwin.tar.gz`
- macOS, Intel: `libinky-x86_64-apple-darwin.tar.gz`
- Linux, x86-64: `libinky-x86_64-unknown-linux-gnu.tar.gz`
- Linux, ARM64: `libinky-aarch64-unknown-linux-gnu.tar.gz`
- Alpine Linux, x86-64: `libinky-x86_64-unknown-linux-musl.tar.gz`
- Alpine Linux, ARM64: `libinky-aarch64-unknown-linux-musl.tar.gz`
- Windows, x86-64: `libinky-x86_64-pc-windows-msvc.tar.gz`

Each archive has one file: `libinky.dylib` on macOS, `libinky.so` on Linux and `inky.dll` on Windows. Put that file in the folder of the package. On a Mac with Apple silicon:

```bash
curl -L https://github.com/foundation/inky/releases/download/v2.0.0-beta.15/libinky-aarch64-apple-darwin.tar.gz \
  | tar xz -C "$(python -c 'import inky, os; print(os.path.dirname(inky.__file__))')"
```

For another system, change the name of the file. Take the release with the same version as the package. The release also has `SHA256SUMS.txt`, to check the download.

Check that it runs:

```bash
python -c 'import inky; print(inky.version())'
```

This prints the version of the library, such as `2.0.0-beta.15`.

What to know about the library:

- **Where the package looks.** First in its own folder, then in `/usr/local/lib`, then in `/usr/lib`. A library in `/usr/local/lib` serves every virtual environment on the machine, so it is a good place in a Docker image. On Windows, use the folder of the package. This command prints it:

  ```bash
  python -c "import inky, os; print(os.path.dirname(inky.__file__))"
  ```

- **There is no setting for the path.** The package reads no environment variable. A library that you build yourself goes in one of the same places. See [Building the Shared Library](bindings.md#building-the-shared-library).
- **The library loads on the first call.** `import inky` always works. A missing library shows as an error when your code first calls a function. [When a build fails](#when-a-build-fails) has a check for the start of the app.
- **A web server and a worker need nothing more.** The package loads the library with `ctypes`, which is a part of Python. There is no setting to turn on, so a script, a web server and a queue worker all use it in the same way. Each process loads the library one time. Builds can run in several threads at the same time, and a process that forks after the load can build too.
- **Update the two together.** `pip install --upgrade inky-email` changes the Python code and leaves the library file as it is. A new virtual environment has no library. Put the download step in your Dockerfile or deploy script, next to `pip install`.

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

This is the folder that `inky init` makes. If you have the [command line tool](cli.md), `inky init emails` creates it with a starter email. You do not need the tool to send email, but it gives you a live preview of the same files (see [Preview and check](#preview-and-check)).

**One rule for paths.** Every path in a template is relative to the folder you give to `inky.build`. In this setup that folder is `emails/src/emails`. So the layout is `../layouts/default.html` in every file, also in a partial that sits in another folder.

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

The attributes of `<layout>` fill the `$title$` and `$preheader$` places of the layout. The `{{ ... }}` tags are filled from the data that your Python code gives.

The content starts with a `<row>` and has no `<container>`, because the layout has the container. [Component Reference](components.md) has every tag.

## Build an email

One call builds an email:

```python
from pathlib import Path

import inky

emails_dir = Path(__file__).parent / "emails" / "src" / "emails"

result = inky.build(
    (emails_dir / "welcome.inky").read_text(encoding="utf-8"),
    str(emails_dir),
    data={
        "customer": {"name": "Priya Patel"},
        "plan": "Monthly",
        "confirm_url": "https://northwindcoffee.example/confirm/abc123",
        "unsubscribe_url": "https://northwindcoffee.example/unsubscribe/abc123",
    },
    plain_text=True,
)

result.html      # the email, ready to send
result.text      # the plain text part
result.warnings  # notes from the build, as a list of strings
```

The arguments are the template as a string, the folder that its paths are relative to, and the options as keyword arguments. Give the folder as a string: `inky.build` does not take a `Path` object.

`build` reads the layout and the partials, fills in the data, compiles the theme, turns the Inky tags into tables and writes the styles onto the tags. The result is the same, byte for byte, as `inky build` gives for the same files.

## A renderer for your app

Put the call in one class, so the rest of the app does not know about folders and options. `app/mail.py`:

```python
from __future__ import annotations

import html
import logging
from pathlib import Path
from typing import Any

import inky
from inky import BuildResult

logger = logging.getLogger(__name__)


class EmailRenderer:
    """Builds the emails of the app. One instance for the whole app."""

    def __init__(
        self,
        emails_dir: str | Path,
        variables: dict[str, str] | None = None,
    ) -> None:
        """
        emails_dir: the folder with the .inky files (emails/src/emails)
        variables:  theme values from your settings, such as a brand color
        """
        self._emails_dir = Path(emails_dir)
        self._variables = dict(variables or {})

    def render(self, name: str, data: dict[str, Any] | None = None) -> BuildResult:
        """An email that is a file: render("receipt", {...}) builds receipt.inky."""
        file = self._emails_dir / f"{name}.inky"
        if not file.is_file():
            raise ValueError(f"There is no email named '{name}'.")

        return self._build(file.read_text(encoding="utf-8"), data)

    def render_body(
        self,
        body: str,
        title: str,
        data: dict[str, Any] | None = None,
    ) -> BuildResult:
        """An email whose body is a string, such as text from your database."""
        # The title goes into an attribute, so escape it.
        layout = '<layout src="../layouts/default.html" title="{}">'.format(
            html.escape(title)
        )

        return self._build(layout + "\n" + body, data)

    def _build(self, source: str, data: dict[str, Any] | None) -> BuildResult:
        result = inky.build(
            source,
            str(self._emails_dir),
            data=data or {},
            variables=self._variables,
            plain_text=True,
        )

        for warning in result.warnings:
            logger.warning("Inky: %s", warning)

        return result
```

Three things in `_build()` are on purpose:

- **`data` is always there, also when it is empty.** Inky fills in the `{{ ... }}` tags only when the options have `data`. An empty dict counts as data. `None` does not: it is the same as no `data`. Without the option the tags stay in the email as text. That is right when another system fills them in later, and wrong here.
- **`plain_text=True`.** Every email gets a plain text part, for a mail client or a reader that does not show HTML. Without the option, `result.text` is `None`.
- **The warnings go to the log.** A warning does not stop an email. It tells you about a mistake that Inky worked around, such as a misspelled variable in the theme file or an option it does not know.

Use it like this:

```python
from pathlib import Path

from app.mail import EmailRenderer

renderer = EmailRenderer(Path(__file__).parent / "emails" / "src" / "emails")

result = renderer.render("welcome", {
    "customer": {"name": "Priya Patel"},
    "plan": "Monthly",
    "confirm_url": "https://northwindcoffee.example/confirm/abc123",
    "unsubscribe_url": "https://northwindcoffee.example/unsubscribe/abc123",
})
```

Make one `EmailRenderer` when the app starts, in a module that the rest of the app imports, and use it where you send email. Making it does not load the library. The first build does.

## Data

The data is a Python dict. A template reads it with `{{ ... }}`, `{% if %}` and `{% for %}`. The syntax is the one of Jinja and Twig. [Data Merging](data-merging.md) has all of it.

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

```python
result = renderer.render("receipt", {
    "customer": {"name": "Priya Patel"},
    "order": {
        "number": "NW-20931",
        "total": "$50.50",
        "tracking_url": "https://northwindcoffee.example/track/NW-20931",
        "items": [
            {"name": "Sumatra Mandheling, 12 oz", "qty": 2, "price": "$32.00"},
            {"name": "Kenya AA, 12 oz", "qty": 1, "price": "$18.50"},
        ],
    },
    "unsubscribe_url": "https://northwindcoffee.example/unsubscribe/abc123",
})
```

What to know about data:

- **Values are escaped.** `{{ customer.name }}` is safe for a name that a person typed. A name such as `<b>Ada` shows as text and adds no markup. Use `{{ value | safe }}` only for HTML that your own code made.
- **Format in Python.** Give money, dates and numbers as finished strings (`"$50.50"`). The template then needs no logic for them. The package also sends the data to the library as JSON, so a `datetime`, a `date` or a `Decimal` in the data raises a `TypeError`.
- **The layout attributes take data too.** The title of the receipt above has the order number in it.
- **A missing value prints nothing.** `{{ plan }}` is empty when the data has no `plan`.
- **A value that is `None` prints the word `None`.** `True` prints `True`. A database gives `None` for an empty column. Leave such a key out of the data, or write `{{ customer.phone or '' }}` in the template.
- **A missing parent stops the build.** `{{ customer.name }}` when the data has no `customer` raises an `InkyBuildError` with the message `undefined value`. Give every email all of its top level keys, or guard the part: `{% if customer %}...{% endif %}`.

## Send the email

Inky builds the email. Your mail code sends it. Python has what it needs in the standard library, so there is nothing to install:

```python
import os
import smtplib
from email.message import EmailMessage

result = renderer.render("receipt", data)

message = EmailMessage()
message["From"] = "Northwind Coffee <orders@northwindcoffee.example>"
message["To"] = "priya@example.com"
message["Subject"] = "Your receipt for order NW-20931"
message.set_content(result.text)
message.add_alternative(result.html, subtype="html")

with smtplib.SMTP(os.environ["SMTP_HOST"], 587) as smtp:
    smtp.starttls()
    smtp.login(os.environ["SMTP_USER"], os.environ["SMTP_PASSWORD"])
    smtp.send_message(message)
```

Call `set_content()` with the text first, and `add_alternative()` with the HTML second. The result is one `multipart/alternative` message with two parts, and each mail client shows the part it can.

With another library the two values go to the same two places: in Django they are the `body` of an `EmailMultiAlternatives` and its `attach_alternative(result.html, "text/html")`.

### The subject from the template

The subject above is written in Python, and the title of the email is written in the template. To write the text once, read the subject from the built email:

```python
import html
import re


def subject_of(email_html: str) -> str:
    match = re.search(r"<title>(.*?)</title>", email_html, re.DOTALL)

    return html.unescape(match.group(1)) if match else ""


message["Subject"] = subject_of(result.html)
```

The last line takes the place of the fixed subject in the code above. Set the subject one time only: `EmailMessage` refuses a second `Subject` with a `ValueError`.

The `title` attribute of the `<layout>` tag is then the subject line, and it can use the data: `title="Your receipt for order {{ order.number }}"`.

## A theme value from your settings

Some values of the theme belong to the app and not to a file: a brand color that an admin picks, or a color for each customer of a product with many tenants. Pass them as `variables`:

```python
renderer = EmailRenderer(
    Path(__file__).parent / "emails" / "src" / "emails",
    {"primary-color": settings.brand_color},   # "#0f766e"
)
```

A name is the name of the variable without the `$`. `inky.variables()` lists them all.

**The theme file wins over `variables`.** A variable that `theme.scss` sets keeps the value of the file. To let a setting change it, mark the value in the file as a default:

```scss
$primary-color: #6f4e37 !default;
```

The file now gives the color for an app that has no setting, and `variables` changes it for one that has.

A value in `variables` is safe to take from a settings screen. Inky accepts one plain CSS value, such as a color, a size or a font list, and refuses anything that could add CSS of its own. A value that it refuses stops the build with an `InkyBuildError`, and so does a name that the stylesheet does not have. So check a value when an admin saves it, not when an email goes out.

## An email that is not a file

Some emails have a body that a person writes in your app: a newsletter in an admin screen, or a template that each customer edits. The body is then a string in your database. `render_body()` of the class above puts the layout around it:

```python
result = renderer.render_body(
    campaign.body,                # "<row><column><h1>Hi {{ first_name }}</h1>...</column></row>"
    campaign.subject,
    {"first_name": subscriber.first_name, "unsubscribe_url": unsubscribe_url},
)
```

The body can use every Inky component and the same data tags. It gets the theme and the layout of every other email.

**Build only a body that you trust.** A template can name any file that the Python process can read, for example `<include src="/etc/passwd">`. A body from your own staff is fine. Do not build a body from a visitor or an unknown user this way.

### A part of an email

If another system has the layout and Inky makes only a part of the email, build a fragment. The result has no `<html>`, `<head>` or `<body>`, and it has the styles of the components only, so the text around it keeps its look:

```python
result = inky.build(body, None, fragment=True, framework_css="components")
```

See [Building a part of an email](bindings.md#build-pipeline).

## With Jinja2 or Django templates

Your app may already make its HTML with Jinja2 or with Django templates, and you may want the same for email: your filters, your translations, your URL helpers.

Do it in this order: **your template engine first, then Inky**. Render the email to a string of HTML with Inky tags, and build that string. With Jinja2:

```python
from jinja2 import Environment, FileSystemLoader

env = Environment(loader=FileSystemLoader("templates"), autoescape=True)

source = env.get_template("emails/receipt.inky.jinja").render(data)   # Jinja2 fills in the data

result = inky.build(source, str(emails_dir), plain_text=True)
```

The email file is the same as before, now as a template of your engine. The layout, the partials and the theme stay Inky files, and `build` reads them as before.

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

3. **Do not turn the order around.** If Inky builds first and your engine fills in the data after, the HTML parser moves a `{% for %}` that is around the rows of a table out of the table, and the email breaks. Jinja2 then stops with `'item' is undefined`. There is one way to build first, for an email that goes to many people with the same layout: the loop goes in `<raw>` and the build runs with `inline_css=False`, so the styles stay in a `<style>` block and are not written onto the tags. Example 10 of [inky-example-python](https://github.com/foundation/inky-example-python) shows it with Jinja2, with both orders timed.

Two more things are particular to Jinja2:

- **Turn on `autoescape`.** Jinja2 does not escape values unless you ask. With `autoescape=True` a name such as `<b>Ada` shows as text, as it does with Inky's own data.
- **A key named `items` needs brackets.** In Jinja2, `order.items` is the `items` method of the dict and not your list, and the loop fails. Write `{% for item in order["items"] %}` in the Jinja2 file. Inky reads both forms.

With these rules the result is the same, byte for byte, as the build with Inky's own data.

The same rules apply to Django templates. The call is then:

```python
from django.template.loader import render_to_string

source = render_to_string("emails/receipt.inky.html", data)   # Django fills in the data

result = inky.build(source, str(emails_dir), plain_text=True)
```

Django escapes values by default, and it reads `order.items` as the key. So the receipt needs only the change of rule 2.

## Preview and check

The folder is an Inky project, so the [command line tool](cli.md) works on the same files that your app sends.

**Preview while you write.** In the `emails` folder:

```bash
inky serve
```

This opens a preview that reloads when you save a file. It fills the templates from the sample data in `data/`: `data/receipt.json` goes with `receipt.inky`. Keep one sample file for each email, with the same keys that your Python code gives.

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

**Test that every email builds.** A test that builds each email with its sample data finds a broken template before a customer does. With pytest, in `tests/test_emails.py`:

```python
import json
from pathlib import Path

import pytest

from app.mail import EmailRenderer

ROOT = Path(__file__).parent.parent / "emails"
NAMES = sorted(file.stem for file in (ROOT / "src" / "emails").glob("*.inky"))


@pytest.mark.parametrize("name", NAMES)
def test_email_builds(name: str) -> None:
    data = json.loads((ROOT / "data" / f"{name}.json").read_text(encoding="utf-8"))

    result = EmailRenderer(ROOT / "src" / "emails").render(name, data)

    assert result.warnings == []
    assert "{{" not in result.html
    assert result.text
```

Run it with `python -m pytest` in the folder of the app. That form puts the folder on the import path, so the test finds `app.mail`.

## When a build fails

`inky.build` raises `inky.InkyBuildError` when it cannot make the email. The message starts with what is wrong:

- `Failed to load layout`: the layout file is not there. The message has the path that Inky looked at.
- `Failed to include`: a partial is not there.
- `SCSS compilation failed`: an error in the theme or in a Sass block, with the line. Also a name or a value in `variables` that Inky does not accept.
- `Template merge failed`: an error in a data tag, or a missing parent.

Decide what your app does then. For most emails the right thing is to stop and report: the job fails, your error tracker tells you, and the queue tries again after the fix.

```python
from inky import InkyBuildError

try:
    result = renderer.render("receipt", data)
except InkyBuildError as error:
    logger.error(
        "The receipt email did not build: %s (warnings: %s)",
        error,
        error.warnings,
    )

    raise
```

`error.warnings` has the warnings from before the failure, as a list of strings. `InkyBuildError` is a kind of `inky.InkyError`, and that is a `RuntimeError`.

For an email that must go out, such as a password reset, send a plain text message when the build fails. A short text email that arrives is better than a styled one that does not.

To learn at startup that Inky cannot run on a server, call `inky.version()`. The package has no function that only asks, and this call loads the library:

```python
import inky

try:
    engine = inky.version()
except (RuntimeError, OSError) as error:
    logger.critical("Inky cannot run here: %s", error)
else:
    if engine != inky.__version__:
        logger.warning("The Inky package is %s and the library is %s.", inky.__version__, engine)
```

A `RuntimeError` means that the package did not find the library. An `OSError` means that the file is there and the system cannot load it, for example because it is the file for another system. The last lines tell you when the package and the library are not the same version.

## Speed and size

A build is fast. The receipt on this page builds in 3 to 4 milliseconds on a current laptop, so you can build an email for each recipient and need no cache. The first build in a process takes longer, about 15 milliseconds.

Gmail cuts an email off at 102 KB. An email from this page is about 25 KB to 30 KB. If yours gets large, `trim_css=True` leaves out the styles of the components that the email does not use. It takes the welcome email from 25 KB to 15 KB.

## Where to go next

- [Component Reference](components.md): every tag with its attributes
- [Style Reference](styles.md): every variable of the theme
- [Data Merging](data-merging.md): the template syntax
- [Language Bindings](bindings.md#python): every function of the Python package
- [Email Client Compatibility](compatibility.md): what works in which mail client
- [inky-example-python](https://github.com/foundation/inky-example-python): eleven runnable examples. `examples/11-howto-app` is the app of this page.
