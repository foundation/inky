---
raw: true
title: "Inky with PHP"
description: "How to send email from a PHP app with Inky: one theme, one layout, a body for each email, data for each send, and HTML with a plain text part."
nav_group: "How To"
nav_order: 3
---

# Inky with PHP

This page shows how to add Inky to a PHP app. At the end you have:

- one **theme**: the colors and fonts of every email
- one **layout**: the page around every email, with your header and footer
- one small file for each **email**, with only the content of that email
- a `EmailRenderer` class that turns an email and its data into HTML and plain text
- a send through Symfony Mailer

The layout, the theme and the emails are Inky files. Your PHP code gives the data and sends the result.

The app of this page is in [inky-example-php](https://github.com/foundation/inky-example-php), in `examples/11-howto-app`. You can run it, and the ten other examples there.

For every function of the package, see [Language Bindings](bindings.md#php).

## Install

```bash
composer require "foundation/inky:^2.0@beta"
```

Inky 2 is in beta. Composer installs only stable versions unless you name the beta, so the command needs `@beta` until 2.0 is final.

The package needs PHP 8.1 or newer with the FFI extension. It includes the Inky engine for macOS, Linux and Windows, so there is nothing to compile.

Check that it runs:

```bash
php -r 'require "vendor/autoload.php"; echo Inky\Inky::version(), "\n";'
```

### FFI on a web server

On the command line, in a cron job and in a queue worker, FFI works with PHP's default settings. A web request needs one change to `php.ini`:

```ini
ffi.enable = true
```

If you do not want FFI for all code on the server, keep PHP's default and preload Inky. [Enable FFI](bindings.md#enable-ffi) has both ways.

Many apps send email from a queue worker. A worker runs on the command line, so it needs no change.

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

**One rule for paths.** Every path in a template is relative to the folder you give to `Inky::build`. In this setup that folder is `emails/src/emails`. So the layout is `../layouts/default.html` in every file, also in a partial that sits in another folder.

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

The attributes of `<layout>` fill the `$title$` and `$preheader$` places of the layout. The `{{ ... }}` tags are filled from the data that your PHP code gives.

The content starts with a `<row>` and has no `<container>`, because the layout has the container. [Component Reference](components.md) has every tag.

## Build an email

One call builds an email:

```php
use Inky\Inky;

$emailsDir = __DIR__ . '/emails/src/emails';

$result = Inky::build(
    file_get_contents($emailsDir . '/welcome.inky'),
    $emailsDir,
    [
        'data' => [
            'customer' => ['name' => 'Priya Patel'],
            'plan' => 'Monthly',
            'confirm_url' => 'https://northwindcoffee.example/confirm/abc123',
            'unsubscribe_url' => 'https://northwindcoffee.example/unsubscribe/abc123',
        ],
        'plain_text' => true,
    ],
);

$result->html;      // the email, ready to send
$result->text;      // the plain text part
$result->warnings;  // notes from the build, as a list of strings
```

The arguments are the template as a string, the folder that its paths are relative to, and the options.

`build` reads the layout and the partials, fills in the data, compiles the theme, turns the Inky tags into tables and writes the styles onto the tags. The result is the same, byte for byte, as `inky build` gives for the same files.

## A renderer for your app

Put the call in one class, so the rest of the app does not know about folders and options. `src/Mail/EmailRenderer.php`:

```php
<?php

declare(strict_types=1);

namespace App\Mail;

use Inky\BuildResult;
use Inky\Inky;

/**
 * Builds the emails of the app. One instance for the whole app.
 */
final class EmailRenderer
{
    /**
     * @param string                $emailsDir the folder with the .inky files (emails/src/emails)
     * @param array<string, string> $variables theme values from your settings, such as a brand color
     */
    public function __construct(
        private readonly string $emailsDir,
        private readonly array $variables = [],
    ) {
    }

    /**
     * An email that is a file: render('receipt', [...]) builds receipt.inky.
     *
     * @param array<string, mixed> $data
     */
    public function render(string $name, array $data = []): BuildResult
    {
        $file = "{$this->emailsDir}/{$name}.inky";
        if (!is_file($file)) {
            throw new \InvalidArgumentException("There is no email named '{$name}'.");
        }

        return $this->build((string) file_get_contents($file), $data);
    }

    /**
     * An email whose body is a string, such as text from your database.
     *
     * @param array<string, mixed> $data
     */
    public function renderBody(string $body, string $title, array $data = []): BuildResult
    {
        $layout = sprintf(
            '<layout src="../layouts/default.html" title="%s">',
            htmlspecialchars($title, ENT_QUOTES),
        );

        return $this->build($layout . "\n" . $body, $data);
    }

    /** @param array<string, mixed> $data */
    private function build(string $source, array $data): BuildResult
    {
        $result = Inky::build($source, $this->emailsDir, [
            'data' => $data,
            'variables' => $this->variables,
            'plain_text' => true,
        ]);

        foreach ($result->warnings as $warning) {
            error_log("Inky: {$warning}");
        }

        return $result;
    }
}
```

Three things in `build()` are on purpose:

- **`data` is always there, also when it is empty.** Inky fills in the `{{ ... }}` tags only when the options have `data`. Without the option the tags stay in the email as text. That is right when another system fills them in later, and wrong here.
- **`'plain_text' => true`.** Every email gets a plain text part. Spam filters expect one, and some readers choose it.
- **The warnings go to the log.** A warning does not stop an email. It tells you about a mistake that Inky worked around, such as a misspelled variable in the theme file or an option it does not know.

Use it like this:

```php
use App\Mail\EmailRenderer;

$renderer = new EmailRenderer(__DIR__ . '/emails/src/emails');

$result = $renderer->render('welcome', [
    'customer' => ['name' => 'Priya Patel'],
    'plan' => 'Monthly',
    'confirm_url' => 'https://northwindcoffee.example/confirm/abc123',
    'unsubscribe_url' => 'https://northwindcoffee.example/unsubscribe/abc123',
]);
```

In an app with a service container, register one `EmailRenderer` and inject it where you send email.

## Data

The data is a PHP array. A template reads it with `{{ ... }}`, `{% if %}` and `{% for %}`. The syntax is the one of Twig and Jinja. [Data Merging](data-merging.md) has all of it.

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

```php
$result = $renderer->render('receipt', [
    'customer' => ['name' => 'Priya Patel'],
    'order' => [
        'number' => 'NW-20931',
        'total' => '$50.50',
        'tracking_url' => 'https://northwindcoffee.example/track/NW-20931',
        'items' => [
            ['name' => 'Sumatra Mandheling, 12 oz', 'qty' => 2, 'price' => '$32.00'],
            ['name' => 'Kenya AA, 12 oz', 'qty' => 1, 'price' => '$18.50'],
        ],
    ],
    'unsubscribe_url' => 'https://northwindcoffee.example/unsubscribe/abc123',
]);
```

What to know about data:

- **Values are escaped.** `{{ customer.name }}` is safe for a name that a person typed. A name such as `<b>Ada` shows as text and adds no markup. Use `{{ value | safe }}` only for HTML that your own code made.
- **Format in PHP.** Give money, dates and numbers as finished strings (`'$50.50'`). The float `50.50` prints as `50.5`, and an object such as a `DateTime` prints as a list of its fields.
- **`null` prints the word `None`.** `true` and `false` print `True` and `False`. For a value that may be `null`, give an empty string, or guard it: `{% if customer.company %}...{% endif %}`.
- **The layout attributes take data too.** The title of the receipt above has the order number in it.
- **A missing value prints nothing.** `{{ plan }}` is empty when the data has no `plan`.
- **A missing parent stops the build.** `{{ customer.name }}` when the data has no `customer` throws a `BuildException` with the message `undefined value`. Give every email all of its top level keys, or guard the part: `{% if customer %}...{% endif %}`.

## Send the email

Inky builds the email. Your mail library sends it. With [Symfony Mailer](https://symfony.com/doc/current/mailer.html):

```bash
composer require symfony/mailer
```

```php
use Symfony\Component\Mailer\Mailer;
use Symfony\Component\Mailer\Transport;
use Symfony\Component\Mime\Email;

$result = $renderer->render('receipt', $data);

$email = (new Email())
    ->from('Northwind Coffee <orders@northwindcoffee.example>')
    ->to('priya@example.com')
    ->subject('Your receipt for order NW-20931')
    ->html($result->html)
    ->text($result->text);

$mailer = new Mailer(Transport::fromDsn($_ENV['MAILER_DSN']));
$mailer->send($email);
```

Give both `html()` and `text()`. The mailer then sends one message with two parts, and each mail client shows the part it can.

With another library the two values go to the same two places: in PHPMailer they are `$mail->Body` and `$mail->AltBody`.

### The subject from the template

The subject above is written in PHP, and the title of the email is written in the template. To write the text once, read the subject from the built email:

```php
function subjectOf(string $html): string
{
    preg_match('~<title>(.*?)</title>~s', $html, $match);

    return html_entity_decode($match[1] ?? '', ENT_QUOTES | ENT_HTML5);
}

$email->subject(subjectOf($result->html));
```

The `title` attribute of the `<layout>` tag is then the subject line, and it can use the data: `title="Your receipt for order {{ order.number }}"`.

## A theme value from your settings

Some values of the theme belong to the app and not to a file: a brand color that an admin picks, or a color for each customer of a product with many tenants. Pass them as `variables`:

```php
$renderer = new EmailRenderer(
    __DIR__ . '/emails/src/emails',
    ['primary-color' => $settings->brandColor],   // '#0f766e'
);
```

A name is the name of the variable without the `$`. `Inky::variables()` lists them all.

**The theme file wins over `variables`.** A variable that `theme.scss` sets keeps the value of the file. To let a setting change it, mark the value in the file as a default:

```scss
$primary-color: #6f4e37 !default;
```

The file now gives the color for an app that has no setting, and `variables` changes it for one that has.

A value in `variables` is safe to take from a settings screen. Inky accepts one plain CSS value, such as a color, a size or a font list, and refuses anything that could add CSS of its own.

A value that Inky refuses, or a name that the stylesheet does not have, stops the build with a `BuildException` (`SCSS compilation failed`). So check a setting when an admin saves it, and not when the email goes out: build one email with the new value, and keep the old value if the build fails.

## An email that is not a file

Some emails have a body that a person writes in your app: a newsletter in an admin screen, or a template that each customer edits. The body is then a string in your database. `renderBody()` of the class above puts the layout around it:

```php
$result = $renderer->renderBody(
    $campaign->body,              // '<row><column><h1>Hi {{ first_name }}</h1>...</column></row>'
    $campaign->subject,
    ['first_name' => $subscriber->firstName, 'unsubscribe_url' => $unsubscribeUrl],
);
```

The body can use every Inky component and the same data tags. It gets the theme and the layout of every other email.

**Build only a body that you trust.** A template can name any file that the PHP process can read, for example `<include src="/etc/passwd">`. A body from your own staff is fine. Do not build a body from a visitor or an unknown user this way.

### A part of an email

If another system has the layout and Inky makes only a part of the email, build a fragment. The result has no `<html>`, `<head>` or `<body>`, and it has the styles of the components only, so the text around it keeps its look:

```php
$result = Inky::build($body, null, [
    'fragment' => true,
    'framework_css' => 'components',
]);
```

See [Building a part of an email](bindings.md#build-pipeline).

## With Twig or Blade

Your app may already make its HTML with Twig or Blade, and you may want the same for email: your filters, your translations, your URL helpers.

Do it in this order: **your template engine first, then Inky**. Render the email to a string of HTML with Inky tags, and build that string:

```php
$source = $twig->render('emails/receipt.inky.twig', $data);   // Twig fills in the data

$result = Inky::build($source, $emailsDir, ['plain_text' => true]);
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

3. **Do not turn the order around.** If Inky builds first and your engine fills in the data after, the HTML parser moves a `{% for %}` that is around the rows of a table out of the table, and the email breaks. There is one way to build first, for an email that goes to many people with the same layout: the loop goes in `<raw>` and the build runs with `'inline_css' => false`, so the styles stay in a `<style>` block and are not written onto the tags. Example 10 of [inky-example-php](https://github.com/foundation/inky-example-php) shows it with Twig, with both orders timed.

With these rules the result is the same, byte for byte, as the build with Inky's own data.

## Preview and check

The folder is an Inky project, so the [command line tool](cli.md) works on the same files that your app sends.

**Preview while you write.** In the `emails` folder:

```bash
inky serve
```

This serves a live preview at `http://127.0.0.1:3000` and builds again when you save a file. It fills the templates from the sample data in `data/`: `data/receipt.json` goes with `receipt.inky`. Keep one sample file for each email, with the same keys that your PHP code gives.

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

**Test that every email builds.** A test that builds each email with its sample data finds a broken template before a customer does. With PHPUnit:

```php
use App\Mail\EmailRenderer;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class EmailsTest extends TestCase
{
    private const ROOT = __DIR__ . '/../emails';

    /** @return iterable<string, array{string}> */
    public static function emails(): iterable
    {
        foreach (glob(self::ROOT . '/src/emails/*.inky') as $file) {
            $name = basename($file, '.inky');
            yield $name => [$name];
        }
    }

    #[DataProvider('emails')]
    public function testEmailBuilds(string $name): void
    {
        $data = json_decode(file_get_contents(self::ROOT . "/data/{$name}.json"), true, flags: JSON_THROW_ON_ERROR);

        $result = (new EmailRenderer(self::ROOT . '/src/emails'))->render($name, $data);

        self::assertSame([], $result->warnings);
        self::assertStringNotContainsString('{{', $result->html);
        self::assertNotSame('', $result->text);
    }
}
```

## When a build fails

`Inky::build` throws `Inky\BuildException` when it cannot make the email. The message starts with what is wrong:

- `Failed to load layout`: the layout file is not there. The message has the path that Inky looked at.
- `Failed to include`: a partial is not there.
- `SCSS compilation failed`: an error in the theme or in a Sass block, with the line. Also a name or a value in `variables` that Inky does not accept.
- `Template merge failed`: an error in a data tag, or a missing parent.

Decide what your app does then. For most emails the right thing is to stop and report: the job fails, your error tracker tells you, and the queue tries again after the fix.

```php
use Inky\BuildException;

try {
    $result = $renderer->render('receipt', $data);
} catch (BuildException $e) {
    $logger->error('The receipt email did not build.', [
        'reason' => $e->getMessage(),
        'warnings' => $e->warnings,
    ]);

    throw $e;
}
```

For an email that must go out, such as a password reset, send a plain text message when the build fails. A short text email that arrives is better than a styled one that does not.

To learn at startup that Inky cannot run on a server, for example because FFI is off:

```php
use Inky\Driver\FfiDriver;

if (!FfiDriver::isAvailable()) {
    $logger->critical('Inky cannot run here: ' . FfiDriver::whyUnavailable());
}
```

## Speed and size

A build is fast. The receipt on this page builds in about 3 milliseconds on a current laptop, so you can build an email for each recipient and need no cache.

Gmail cuts an email off at 102 KB. An email from this page is about 25 KB to 30 KB. If yours gets large, `'trim_css' => true` leaves out the styles of the components that the email does not use. It takes the welcome email from 25 KB to 15 KB.

## Where to go next

- [Component Reference](components.md): every tag with its attributes
- [Style Reference](styles.md): every variable of the theme
- [Data Merging](data-merging.md): the template syntax
- [Language Bindings](bindings.md#php): every function of the PHP package
- [Email Client Compatibility](compatibility.md): what works in which mail client
- [inky-example-php](https://github.com/foundation/inky-example-php): eleven runnable examples. `examples/11-howto-app` is the app of this page.
