---
raw: true
title: "Inky with Ruby"
description: "How to send email from a Ruby app with Inky: one theme, one layout, a body for each email, data for each send, and HTML with a plain text part."
nav_group: "How To"
nav_order: 5
---

# Inky with Ruby

This page shows how to add Inky to a Ruby app. At the end you have:

- one **theme**: the colors and fonts of every email
- one **layout**: the page around every email, with your header and footer
- one small file for each **email**, with only the content of that email
- an `EmailRenderer` class that turns an email and its data into HTML and plain text
- a send through the `mail` gem

The layout, the theme and the emails are Inky files. Your Ruby code gives the data and sends the result.

The app of this page is in [inky-example-ruby](https://github.com/foundation/inky-example-ruby), in `examples/11-howto-app`. You can run it, and the ten other examples there.

For every function of the gem, see [Language Bindings](bindings.md#ruby).

## Install

```bash
gem install inky-email --pre
```

Or in your `Gemfile`:

```ruby
gem "inky-email", "~> 2.0.beta"
```

Inky 2 is in beta. RubyGems installs only stable versions unless you ask for a beta, so the command needs `--pre` and the version in the Gemfile needs `.beta` until 2.0 is final. A plain `"~> 2.0"` finds no version today.

The gem is named `inky-email`, and your code loads it with `require "inky"`. The older gem `inky-rb` is Inky 1 and is a different library.

The gem needs Ruby 2.7 or newer. It is one Ruby file that calls the Inky engine, a native library, through Fiddle.

On Ruby 4.0 or newer, the Gemfile needs one more line:

```ruby
gem "fiddle"
```

From Ruby 4.0, Fiddle is a gem that Bundler loads only when the Gemfile names it. Without the line, `require "inky"` raises `LoadError: cannot load such file -- fiddle`.

### The Inky engine

The gem does not include the engine. You add it once, as one file. Each [release of Inky](https://github.com/foundation/inky/releases) has the file for these systems:

- macOS, Apple silicon: `libinky-aarch64-apple-darwin.tar.gz`
- macOS, Intel: `libinky-x86_64-apple-darwin.tar.gz`
- Linux with glibc 2.17 or newer (Debian, Ubuntu, RHEL, AlmaLinux, Amazon Linux), x86-64: `libinky-x86_64-unknown-linux-gnu.tar.gz`
- Linux with glibc 2.17 or newer, ARM64: `libinky-aarch64-unknown-linux-gnu.tar.gz`
- Linux with musl (Alpine), x86-64: `libinky-x86_64-unknown-linux-musl.tar.gz`
- Linux with musl (Alpine), ARM64: `libinky-aarch64-unknown-linux-musl.tar.gz`
- Windows, x86-64: `libinky-x86_64-pc-windows-msvc.tar.gz`

Each download holds one file: `libinky.dylib` for macOS, `libinky.so` for Linux, `inky.dll` for Windows.

Take the file from the release that has the same version as the gem. RubyGems writes the version `2.0.0-beta.15` as `2.0.0.pre.beta.15`. This command puts the file in the gem, for Inky 2.0.0-beta.15 on a Mac with Apple silicon:

```bash
curl -L https://github.com/foundation/inky/releases/download/v2.0.0-beta.15/libinky-aarch64-apple-darwin.tar.gz \
  | tar -xz -C "$(bundle info inky-email --path)/lib"
```

Without Bundler, the folder is `"$(dirname "$(gem which inky)")"`.

An installed gem looks for the file in three places, in this order:

1. the `lib` folder of the gem, next to `inky.rb`
2. `/usr/local/lib`
3. `/usr/lib`

The gem reads no environment variable for another place. A library that you build yourself goes in one of the three too. [Building the Shared Library](bindings.md#building-the-shared-library) shows how to build it.

The folder of the gem needs no root access. But `bundle install` makes that folder without the engine, and each version of the gem has a folder of its own. So run the command in every place that runs `bundle install`: your machine, the CI, the build of the server. Run it again after you update the gem.

A file in `/usr/local/lib` stays there when the gem is installed again or updated. That folder needs root access.

Check that it runs:

```bash
bundle exec ruby -e 'require "inky"; puts Inky.version'
```

A web server, a job worker and a script need no settings. The gem loads the engine one time, when your code runs `require "inky"`. Builds work in several threads at the same time, and in a process that was forked after the engine was loaded.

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

**One rule for paths.** Every path in a template is relative to the folder you give to `Inky.build` as `base_path`. In this setup that folder is `emails/src/emails`. So the layout is `../layouts/default.html` in every file, also in a partial that sits in another folder.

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

The attributes of `<layout>` fill the `$title$` and `$preheader$` places of the layout. The `{{ ... }}` tags are filled from the data that your Ruby code gives.

The content starts with a `<row>` and has no `<container>`, because the layout has the container. [Component Reference](components.md) has every tag.

## Build an email

One call builds an email:

```ruby
require "inky"

emails_dir = File.expand_path("emails/src/emails", __dir__)

result = Inky.build(
  File.read(File.join(emails_dir, "welcome.inky")),
  base_path: emails_dir,
  data: {
    customer: { name: "Priya Patel" },
    plan: "Monthly",
    confirm_url: "https://northwindcoffee.example/confirm/abc123",
    unsubscribe_url: "https://northwindcoffee.example/unsubscribe/abc123",
  },
  plain_text: true,
)

result.html      # the email, ready to send
result.text      # the plain text part
result.warnings  # notes from the build, as an array of strings
```

The first argument is the template as a string. `base_path` is the folder that its paths are relative to. Every other keyword is an option.

`build` reads the layout and the partials, fills in the data, compiles the theme, turns the Inky tags into tables and writes the styles onto the tags. The result is the same, byte for byte, as `inky build` gives for the same files.

## A renderer for your app

Put the call in one class, so the rest of the app does not know about folders and options. `lib/email_renderer.rb`:

```ruby
# frozen_string_literal: true

require "cgi/escape"
require "inky"

# Builds the emails of the app. One instance for the whole app.
class EmailRenderer
  # emails_dir: the folder with the .inky files (emails/src/emails)
  # variables:  theme values from your settings, such as a brand color
  def initialize(emails_dir, variables: {})
    @emails_dir = emails_dir
    @variables = variables
  end

  # An email that is a file: render("receipt", {...}) builds receipt.inky.
  def render(name, data = {})
    file = File.join(@emails_dir, "#{name}.inky")
    raise ArgumentError, "There is no email named '#{name}'." unless File.file?(file)

    build(File.read(file), data)
  end

  # An email whose body is a string, such as text from your database.
  def render_body(body, title:, data: {})
    layout = %(<layout src="../layouts/default.html" title="#{CGI.escapeHTML(title)}">)

    build("#{layout}\n#{body}", data)
  end

  private

  def build(source, data)
    result = Inky.build(
      source,
      base_path: @emails_dir,
      data: data || {},
      variables: @variables,
      plain_text: true,
    )

    result.warnings.each { |warning| warn "Inky: #{warning}" }

    result
  end
end
```

Three things in `build` are on purpose:

- **`data` is always a hash, also when it is empty.** Inky fills in the `{{ ... }}` tags only when the options have `data`, and an empty hash counts. Without the option, or with `nil`, the tags stay in the email as text. That is right when another system fills them in later, and wrong here.
- **`plain_text: true`.** Every email gets a plain text part. Spam filters expect one, and some readers choose it.
- **The warnings go to standard error.** A warning does not stop an email. It tells you about a mistake that Inky worked around, such as a misspelled theme variable or an option it does not know. If the app has a logger, write them there.

Use it like this:

```ruby
require_relative "lib/email_renderer"

renderer = EmailRenderer.new(File.expand_path("emails/src/emails", __dir__))

result = renderer.render("welcome", {
  customer: { name: "Priya Patel" },
  plan: "Monthly",
  confirm_url: "https://northwindcoffee.example/confirm/abc123",
  unsubscribe_url: "https://northwindcoffee.example/unsubscribe/abc123",
})
```

Make one `EmailRenderer` when the app starts, and use it in every place that sends email.

## Data

The data is a Ruby hash. The keys can be symbols or strings, at every level, so a hash from `JSON.parse` works as it is. A template reads the data with `{{ ... }}`, `{% if %}` and `{% for %}`. The syntax is the one of Twig and Jinja. [Data Merging](data-merging.md) has all of it.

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

```ruby
result = renderer.render("receipt", {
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
})
```

What to know about data:

- **Values are escaped.** `{{ customer.name }}` is safe for a name that a person typed. A name such as `<b>Ada` shows as text and adds no markup. Use `{{ value | safe }}` only for HTML that your own code made.
- **Format in Ruby.** Give money, dates and numbers as finished strings (`"$50.50"`). The template then needs no logic for them. An object such as a `BigDecimal` or a `Time` is written with its `to_s`, and that is seldom what an email needs: `0.505e2`, `2026-12-31 08:00:00 UTC`.
- **The layout attributes take data too.** The title of the receipt above has the order number in it.
- **A missing value prints nothing.** `{{ plan }}` is empty when the data has no `plan`.
- **`nil` is not a missing value.** A key with the value `nil` prints `None`. Leave the key out, or give an empty string.
- **A missing parent stops the build.** `{{ customer.name }}` when the data has no `customer` raises an `Inky::BuildError` with `undefined value` in the message. Give every email all of its top level keys, or guard the part: `{% if customer %}...{% endif %}`.

## Send the email

Inky builds the email. Your mail library sends it. This page uses the [mail](https://github.com/mikel/mail) gem. Add it to the `Gemfile`:

```ruby
gem "mail"
```

Set the SMTP server one time, when the app starts:

```ruby
require "mail"

Mail.defaults do
  delivery_method :smtp,
    address: ENV.fetch("SMTP_HOST"),
    port: ENV.fetch("SMTP_PORT", "587").to_i,
    user_name: ENV["SMTP_USER"],
    password: ENV["SMTP_PASSWORD"],
    authentication: :plain
end
```

Then build and send:

```ruby
result = renderer.render("receipt", data)

mail = Mail.new
mail.from = "Northwind Coffee <orders@northwindcoffee.example>"
mail.to = "priya@example.com"
mail.subject = "Your receipt for order NW-20931"
mail.text_part = Mail::Part.new(content_type: "text/plain; charset=UTF-8", body: result.text)
mail.html_part = Mail::Part.new(content_type: "text/html; charset=UTF-8", body: result.html)

mail.deliver!
```

Give both `text_part` and `html_part`. The gem then sends one `multipart/alternative` message with two parts, and each mail client shows the part it can. Inky gives both strings in UTF-8, so name that charset on each part.

In a test, use `delivery_method :test`. `deliver!` then sends nothing and keeps the message in `Mail::TestMailer.deliveries`.

### The subject from the template

The subject above is written in Ruby, and the title of the email is written in the template. To write the text once, read the subject from the built email:

```ruby
require "cgi/escape"

def subject_of(html)
  CGI.unescapeHTML(html[%r{<title>(.*?)</title>}m, 1].to_s)
end

mail.subject = subject_of(result.html)
```

The `title` attribute of the `<layout>` tag is then the subject line, and it can use the data: `title="Your receipt for order {{ order.number }}"`.

## A theme value from your settings

Some values of the theme belong to the app and not to a file: a brand color that an admin picks, or a color for each customer of a product with many tenants. Pass them as `variables`:

```ruby
renderer = EmailRenderer.new(
  File.expand_path("emails/src/emails", __dir__),
  variables: { "primary-color" => settings.brand_color },   # "#0f766e"
)
```

A name is the name of the variable without the `$`. Write it with hyphens, as the stylesheet does: there is no variable `primary_color`, and the build fails for a name that the stylesheet does not have. `Inky.variables` lists them all.

**The theme file wins over `variables`.** A variable that `theme.scss` sets keeps the value of the file. To let a setting change it, mark the value in the file as a default:

```scss
$primary-color: #6f4e37 !default;
```

The file now gives the color for an app that has no setting, and `variables` changes it for one that has.

A value in `variables` is safe to take from a settings screen. Inky accepts one plain CSS value, such as a color, a size or a font list, and refuses anything that could add CSS of its own. The build then fails.

## An email that is not a file

Some emails have a body that a person writes in your app: a newsletter in an admin screen, or a template that each customer edits. The body is then a string in your database. `render_body` of the class above puts the layout around it:

```ruby
result = renderer.render_body(
  campaign.body,              # '<row><column><h1>Hi {{ first_name }}</h1>...</column></row>'
  title: campaign.subject,
  data: { first_name: subscriber.first_name, unsubscribe_url: unsubscribe_url },
)
```

The body can use every Inky component and the same data tags. It gets the theme and the layout of every other email.

`render_body` escapes the title with `CGI.escapeHTML`, because the title goes into an attribute of the `<layout>` tag. A `"` in a subject would end the attribute there.

**Build only a body that you trust.** A template can name any file that the Ruby process can read, for example `<include src="/etc/passwd">`. A body from your own staff is fine. Do not build a body from a visitor or an unknown user this way.

### A part of an email

If another system has the layout and Inky makes only a part of the email, build a fragment. The result has no `<html>`, `<head>` or `<body>`, and it has the styles of the components only, so the text around it keeps its look:

```ruby
result = Inky.build(body, fragment: true, framework_css: "components")
```

See [Building a part of an email](bindings.md#build-pipeline).

## With ERB

Your app may already make its HTML with ERB, and you may want the same for email: your helpers, your translations, your URL helpers.

Do it in this order: **ERB first, then Inky**. Render the email to a string of HTML with Inky tags, and build that string:

```ruby
require "erb"
include ERB::Util   # h() escapes a value for HTML

erb = ERB.new(File.read("emails/templates/receipt.inky.erb"))
source = erb.result_with_hash(data)   # ERB fills in the data

result = Inky.build(source, base_path: emails_dir, plain_text: true)
```

The email is the same as before, now with ERB tags. `emails/templates/receipt.inky.erb`:

```erb
<layout src="../layouts/default.html" title="Your receipt for order <%= h order[:number] %>" preheader="Order <%= h order[:number] %>: <%= h order[:total] %>" unsubscribe_url="<%= h unsubscribe_url %>">
<row>
  <column>
    <h1>Thanks for your order, <%= h customer[:name] %></h1>
    <p>Order <%= h order[:number] %> is on its way.</p>
    <data-table>
      <thead>
        <tr><th>Item</th><th class="text-right">Qty</th><th class="text-right">Price</th></tr>
      </thead>
      <tbody>
        <% order[:items].each do |item| %>
        <tr><td><%= h item[:name] %></td><td class="text-right"><%= h item[:qty] %></td><td class="text-right"><%= h item[:price] %></td></tr>
        <% end %>
        <tr><td colspan="2" class="text-right"><strong>Total</strong></td><td class="text-right"><strong><%= h order[:total] %></strong></td></tr>
      </tbody>
    </data-table>
    <% if order[:tracking_url] %>
    <button href="<%= h order[:tracking_url] %>">Track the parcel</button>
    <% end %>
  </column>
</row>
```

`result_with_hash` makes each top level key of the data a variable of the template. ERB reads the rest as plain Ruby, so `order[:number]` needs a hash with symbol keys.

The layout, the partials and the theme stay Inky files, and `build` reads them as before.

Four rules make this work:

1. **Pass no `data` to Inky.** ERB has filled in the values. If Inky reads the result a second time, a name that a person typed as `{{ something }}` is read as a tag. The `EmailRenderer` class above always passes `data`, so call `Inky.build` here.
2. **Escape every value with `h`.** ERB writes a value as it is, and Inky then reads it as part of the template. A name such as `<b>Ada` adds markup. A name such as `<include src="/etc/passwd">` puts that file in the email. With `h`, both show as text.
3. **Give the layout its values as attributes.** The layout and the partials are not ERB templates, and Inky gets no data, so a `{{ ... }}` tag in them is not filled. Pass each value on the `<layout>` tag, where ERB fills it:

   ```erb
   <layout src="../layouts/default.html" title="Your receipt for order <%= h order[:number] %>" unsubscribe_url="<%= h unsubscribe_url %>">
   ```

   The layout hands it to the partial, and the partial uses it as `$unsubscribe_url$`:

   ```html
   <include src="../partials/footer.inky" unsubscribe_url="$unsubscribe_url$">
   ```

   ```html
   <a href="$unsubscribe_url$">Unsubscribe</a>
   ```

4. **Do not turn the order around.** If Inky builds first and ERB fills in the data after, the email breaks. The HTML parser does not know ERB tags. It moves the `<% ... %>` lines that are around the rows of a table out of the table. It also writes the tags that stand in text as `&lt;% ... %&gt;`, so ERB does not run them. There is one way to build first, for an email that goes to many people with the same layout: the loop goes in `<raw>` and the build runs with `inline_css: false`, so the styles stay in a `<style>` block and are not written onto the tags. Example 10 of [inky-example-ruby](https://github.com/foundation/inky-example-ruby) shows it with Liquid, with both orders timed.

With these rules the result is the same, byte for byte, as the build with Inky's own data.

## Preview and check

The folder is an Inky project, so the [command line tool](cli.md) works on the same files that your app sends.

**Preview while you write.** In the `emails` folder:

```bash
inky serve
```

This opens a preview that reloads when you save a file. It fills the templates from the sample data in `data/`: `data/receipt.json` goes with `receipt.inky`. Keep one sample file for each email, with the same keys that your Ruby code gives.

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

**Test that every email builds.** A test that builds each email with its sample data finds a broken template before a customer does. Minitest comes with Ruby, but Bundler loads it only when the `Gemfile` names it:

```ruby
gem "minitest", group: :test
```

The test, in `test/emails_test.rb`:

```ruby
require "json"
require "minitest/autorun"
require_relative "../lib/email_renderer"

class EmailsTest < Minitest::Test
  ROOT = File.expand_path("../emails", __dir__)

  # One test for each email: test_welcome_builds, test_receipt_builds, ...
  Dir.glob("#{ROOT}/src/emails/*.inky").each do |file|
    name = File.basename(file, ".inky")

    define_method("test_#{name}_builds") do
      data = JSON.parse(File.read("#{ROOT}/data/#{name}.json"))

      result = EmailRenderer.new("#{ROOT}/src/emails").render(name, data)

      assert_empty result.warnings
      refute_includes result.html, "{{"
      refute_empty result.text
    end
  end
end
```

```bash
bundle exec ruby test/emails_test.rb
```

## When a build fails

`Inky.build` raises `Inky::BuildError` when it cannot make the email. The message starts with what is wrong:

- `Failed to load layout`: the layout file is not there. The message has the path that Inky looked at.
- `Failed to include`: a partial is not there.
- `SCSS compilation failed`: an error in the theme or in a Sass block, with the line. Also a name or a value in `variables` that Inky does not accept.
- `Template merge failed`: an error in a data tag, or a missing parent.

Decide what your app does then. For most emails the right thing is to stop and report: the job fails, your error tracker tells you, and the queue tries again after the fix.

```ruby
begin
  result = renderer.render("receipt", data)
rescue Inky::BuildError => e
  logger.error("The receipt email did not build: #{e.message}")
  e.warnings.each { |warning| logger.warn("Inky: #{warning}") }

  raise
end
```

`e.warnings` has the notes that the build made before it failed, as an array of strings.

For an email that must go out, such as a password reset, send a plain text message when the build fails. A short text email that arrives is better than a styled one that does not.

To learn at startup that Inky cannot run on a server, for example because the engine is not there, load it when the app starts:

```ruby
begin
  require "inky"
  Inky.version
rescue LoadError, StandardError => e
  warn "Inky cannot run here: #{e.message}"
  raise
end
```

The gem has no method that tests this without an error. `require "inky"` raises a `RuntimeError` when it does not find the engine, a `Fiddle::DLError` when the file is for another system, and a `LoadError` when Fiddle is not in the Gemfile on Ruby 4.0.

## Speed and size

A build is fast. The receipt on this page builds in about 3 milliseconds on a current laptop, so you can build an email for each recipient and need no cache.

Gmail cuts an email off at 102 KB. An email from this page is about 25 KB to 30 KB. If yours gets large, `trim_css: true` leaves out the styles of the components that the email does not use. It takes the welcome email from 25 KB to 15 KB.

## Where to go next

- [Component Reference](components.md): every tag with its attributes
- [Style Reference](styles.md): every variable of the theme
- [Data Merging](data-merging.md): the template syntax
- [Language Bindings](bindings.md#ruby): every function of the Ruby gem
- [Email Client Compatibility](compatibility.md): what works in which mail client
- [inky-example-ruby](https://github.com/foundation/inky-example-ruby): eleven runnable examples. `examples/11-howto-app` is the app of this page.
