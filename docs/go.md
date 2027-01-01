---
raw: true
title: "Inky with Go"
description: "How to send email from a Go app with Inky: one theme, one layout, a body for each email, data for each send, and HTML with a plain text part."
nav_group: "How To"
nav_order: 6
---

# Inky with Go

This page shows how to add Inky to a Go app. At the end you have:

- one **theme**: the colors and fonts of every email
- one **layout**: the page around every email, with your header and footer
- one small file for each **email**, with only the content of that email
- an `EmailRenderer` type that turns an email and its data into HTML and plain text
- a send through `net/smtp`

The layout, the theme and the emails are Inky files. Your Go code gives the data and sends the result.

The app of this page is in [inky-example-go](https://github.com/foundation/inky-example-go), in `examples/11-howto-app`. You can run it, and the ten other examples there.

For every function of the package, see [Language Bindings](bindings.md#go).

## Install

```bash
go get github.com/foundation/inky-go
```

Inky 2 is in beta. `go get` takes the newest commit of the package. The package needs Go 1.25.6 or newer, with cgo and a C compiler.

**The package does not include the Inky engine.** The engine is a native library named `libinky`. The PHP and Node.js packages bring it with them. In Go you install it, and you need it in two places: on the machine that builds your app, and on the machine that runs it.

Each [release of Inky](https://github.com/foundation/inky/releases) has the library for these systems. Take it from the same release as the package: the newest of both.

- macOS (Apple silicon): `libinky-aarch64-apple-darwin.tar.gz`
- macOS (Intel): `libinky-x86_64-apple-darwin.tar.gz`
- Linux (x86_64): `libinky-x86_64-unknown-linux-gnu.tar.gz`
- Linux (ARM64): `libinky-aarch64-unknown-linux-gnu.tar.gz`
- Alpine Linux (x86_64): `libinky-x86_64-unknown-linux-musl.tar.gz`
- Alpine Linux (ARM64): `libinky-aarch64-unknown-linux-musl.tar.gz`

On macOS with Apple silicon:

```bash
curl -fsSLO https://github.com/foundation/inky/releases/latest/download/libinky-aarch64-apple-darwin.tar.gz
tar xzf libinky-aarch64-apple-darwin.tar.gz
sudo mkdir -p /usr/local/lib
sudo cp libinky.dylib /usr/local/lib/
sudo install_name_tool -id /usr/local/lib/libinky.dylib /usr/local/lib/libinky.dylib
```

The last command is for macOS only. A program looks for the library at the path that is written inside the library, and the file from the release has a path of the machine that made it. The command writes the real path. Without it your app builds, and then stops when it starts with `Library not loaded`. A library that you build yourself has the path of its build folder, so run the command for it too. Run the command before the first `go run` or `go build`. A program that Go built before the command keeps the old path in Go's build cache; if that happened, run `go clean -cache` and build again.

On Linux with x86_64:

```bash
curl -fsSLO https://github.com/foundation/inky/releases/latest/download/libinky-x86_64-unknown-linux-gnu.tar.gz
tar xzf libinky-x86_64-unknown-linux-gnu.tar.gz
sudo cp libinky.so /usr/local/lib/
sudo ldconfig
```

You can also build the library from the source of Inky. See [Building the Shared Library](bindings.md#building-the-shared-library).

Check that it runs. `main.go`:

```go
package main

import (
	"fmt"

	inky "github.com/foundation/inky-go"
)

func main() {
	fmt.Println(inky.Version())
}
```

```bash
go run .
```

It prints the version of the engine, such as `2.0.0-beta.16`.

### cgo and the native library

The package calls `libinky` through cgo. That gives three rules.

**cgo must be on.** It is on by default when you build for your own system and have a C compiler. With `CGO_ENABLED=0` the build stops with this message:

```
github.com/foundation/inky-go: build constraints exclude all Go files in ...
```

A build for another system, such as `GOOS=linux` on a Mac, turns cgo off and stops with the same message. Build on the system that you deploy to, with the `libinky` of that system.

**The build needs the library.** The package tells the linker to look in `/usr/local/lib`. If the library is not there, `go build` stops. On macOS the message is `ld: library 'inky' not found`. To keep the library in another folder, name the folder in `CGO_LDFLAGS`:

```bash
export CGO_LDFLAGS="-L/opt/inky/lib"
```

If the library is older than the package, the build stops and names a function that the library does not have, such as `inky_variables`.

**The app needs the library when it runs.** `go build` does not copy `libinky` into your binary. Install the library on the server in the same way as on the machine that builds. For a library in another folder, name the folder when you start the app:

```bash
export DYLD_LIBRARY_PATH=/opt/inky/lib   # macOS
export LD_LIBRARY_PATH=/opt/inky/lib     # Linux
```

`go run` and `go test` build and then run, so they need both settings.

In a Docker image this means two copies. The stage that builds needs a C compiler and `libinky.so`. The image that runs needs `libinky.so` too. An Alpine image takes the musl archive.

**Or put the engine into the binary.** The archives of a release have the shared library only. A build from source also makes a static library, `target/release/libinky.a`. The linker takes the static library when the folder has no shared one. So copy only `libinky.a` to a folder and build with it:

```bash
CGO_LDFLAGS="-L/opt/inky/static" go build -o northwind .
```

On macOS this gives a binary that runs on a machine with no `libinky`. The binary is about 14 MB larger.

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

**One rule for paths.** Every path in a template is relative to the folder you give to `inky.Build`. In this setup that folder is `emails/src/emails`. So the layout is `../layouts/default.html` in every file, also in a partial that sits in another folder.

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

The attributes of `<layout>` fill the `$title$` and `$preheader$` places of the layout. The `{{ ... }}` tags are filled from the data that your Go code gives.

The content starts with a `<row>` and has no `<container>`, because the layout has the container. [Component Reference](components.md) has every tag.

## Build an email

One call builds an email:

```go
emailsDir := "emails/src/emails"

source, err := os.ReadFile(filepath.Join(emailsDir, "welcome.inky"))
if err != nil {
	return err
}

result, err := inky.Build(string(source), emailsDir, &inky.BuildOptions{
	Data: map[string]any{
		"customer":        map[string]any{"name": "Priya Patel"},
		"plan":            "Monthly",
		"confirm_url":     "https://northwindcoffee.example/confirm/abc123",
		"unsubscribe_url": "https://northwindcoffee.example/unsubscribe/abc123",
	},
	PlainText: true,
})
if err != nil {
	return err
}

fmt.Println(result.HTML)     // the email, ready to send
fmt.Println(result.Text)     // the plain text part
fmt.Println(result.Warnings) // notes from the build, as a []string
```

The arguments are the template as a string, the folder that its paths are relative to, and the options.

`Build` reads the layout and the partials, fills in the data, compiles the theme, turns the Inky tags into tables and writes the styles onto the tags. The result is the same, byte for byte, as `inky build` gives for the same files.

## A renderer for your app

Put the call in one type, so the rest of the app does not know about folders and options. `internal/mail/renderer.go`:

```go
// Package mail builds the emails of the app.
package mail

import (
	"errors"
	"fmt"
	"html"
	"io/fs"
	"log"
	"os"
	"path/filepath"

	inky "github.com/foundation/inky-go"
)

// EmailRenderer builds the emails of the app. One value for the whole app.
type EmailRenderer struct {
	emailsDir string
	variables map[string]string
}

// NewEmailRenderer takes the folder with the .inky files (emails/src/emails)
// and theme values from your settings, such as a brand color. The values
// can be nil.
func NewEmailRenderer(emailsDir string, variables map[string]string) *EmailRenderer {
	return &EmailRenderer{emailsDir: emailsDir, variables: variables}
}

// Render builds an email that is a file: Render("receipt", data) builds
// receipt.inky.
func (r *EmailRenderer) Render(name string, data map[string]any) (inky.BuildResult, error) {
	source, err := os.ReadFile(filepath.Join(r.emailsDir, name+".inky"))
	if errors.Is(err, fs.ErrNotExist) {
		return inky.BuildResult{}, fmt.Errorf("there is no email named %q", name)
	}
	if err != nil {
		return inky.BuildResult{}, err
	}

	return r.build(string(source), data)
}

// RenderBody builds an email whose body is a string, such as text from
// your database.
func (r *EmailRenderer) RenderBody(body, title string, data map[string]any) (inky.BuildResult, error) {
	layout := fmt.Sprintf(
		`<layout src="../layouts/default.html" title="%s">`,
		html.EscapeString(title),
	)

	return r.build(layout+"\n"+body, data)
}

func (r *EmailRenderer) build(source string, data map[string]any) (inky.BuildResult, error) {
	if data == nil {
		data = map[string]any{}
	}

	result, err := inky.Build(source, r.emailsDir, &inky.BuildOptions{
		Data:      data,
		Variables: r.variables,
		PlainText: true,
	})
	if err != nil {
		return inky.BuildResult{}, err
	}

	for _, warning := range result.Warnings {
		log.Printf("inky: %s", warning)
	}

	return result, nil
}
```

Three things in `build()` are on purpose:

- **`Data` is always there, also when it is empty.** Inky fills in the `{{ ... }}` tags only when the options have `Data`. Without it the tags stay in the email as text. That is right when another system fills them in later, and wrong here. A `nil` map does not count as data, and an empty map does. So `build()` makes an empty map from `nil`.
- **`PlainText: true`.** Every email gets a plain text part. Spam filters expect one, and some readers choose it.
- **The warnings go to the log.** A warning does not stop an email. It tells you about a mistake that Inky worked around, such as a misspelled variable in the theme file or a linked stylesheet that it cannot read.

Use it like this:

```go
renderer := mail.NewEmailRenderer("emails/src/emails", nil)

result, err := renderer.Render("welcome", map[string]any{
	"customer":        map[string]any{"name": "Priya Patel"},
	"plan":            "Monthly",
	"confirm_url":     "https://northwindcoffee.example/confirm/abc123",
	"unsubscribe_url": "https://northwindcoffee.example/unsubscribe/abc123",
})
```

Make one `EmailRenderer` when the app starts, and pass it to the code that sends email.

### The email files when the app runs

Inky reads the layout, the partials and the theme from the folder each time it builds. So the `emails/src` folder must be on the machine that runs the app. A path such as `emails/src/emails` is relative to the folder that the app runs in, and not to the binary.

To ship one file, put the email files into the binary with `embed`, and write them to a folder when the app starts. In a Go file of the folder that has `emails/` in it:

```go
//go:embed emails/src
var emailFiles embed.FS

func newRenderer() (*mail.EmailRenderer, error) {
	// Inky reads from a folder, so write the files to one.
	dir, err := os.MkdirTemp("", "emails")
	if err != nil {
		return nil, err
	}
	if err := os.CopyFS(dir, emailFiles); err != nil {
		return nil, err
	}

	return mail.NewEmailRenderer(filepath.Join(dir, "emails/src/emails"), nil), nil
}
```

The app makes a new folder each time it starts. Remove it with `os.RemoveAll` when the app stops.

## Data

The data is a `map[string]any`. A template reads it with `{{ ... }}`, `{% if %}` and `{% for %}`. The syntax is the one of Twig and Jinja. [Data Merging](data-merging.md) has all of it.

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

```go
result, err := renderer.Render("receipt", map[string]any{
	"customer": map[string]any{"name": "Priya Patel"},
	"order": map[string]any{
		"number":       "NW-20931",
		"total":        "$50.50",
		"tracking_url": "https://northwindcoffee.example/track/NW-20931",
		"items": []map[string]any{
			{"name": "Sumatra Mandheling, 12 oz", "qty": 2, "price": "$32.00"},
			{"name": "Kenya AA, 12 oz", "qty": 1, "price": "$18.50"},
		},
	},
	"unsubscribe_url": "https://northwindcoffee.example/unsubscribe/abc123",
})
```

What to know about data:

- **Values are escaped.** `{{ customer.name }}` is safe for a name that a person typed. A name such as `<b>Ada` shows as text and adds no markup. Use `{{ value | safe }}` only for HTML that your own code made.
- **Format in Go.** Give money, dates and numbers as finished strings (`"$50.50"`). The template then needs no logic for them.
- **The layout attributes take data too.** The title of the receipt above has the order number in it.
- **A missing value prints nothing.** `{{ plan }}` is empty when the data has no `plan`.
- **A `nil` value prints the word `None`.** A nil pointer does the same, and `true` prints `True`. A database gives `nil` for an empty column. Leave such a key out of the data (`omitempty` does that for a struct field), or write `{{ customer.phone or '' }}` in the template.
- **A missing parent stops the build.** `{{ customer.name }}` when the data has no `customer` returns a `*inky.BuildError` with `undefined value` in the message. Give every email all of its top level keys, or guard the part: `{% if customer %}...{% endif %}`.
- **A struct works too.** The `Data` option of `inky.Build` takes any value that `encoding/json` writes as an object. A struct needs `json` tags with the names that the template reads, such as `` `json:"tracking_url"` ``. Without tags the names are the field names (`TrackingURL`), and the template does not find them.

## Send the email

Inky builds the email. Your mail code sends it. The standard library has what you need: `mime/multipart` makes one message with two parts, and `net/smtp` sends it.

`internal/mail/message.go`:

```go
package mail

import (
	"bytes"
	"fmt"
	"mime"
	"mime/multipart"
	"mime/quotedprintable"
	"net/textproto"
	"time"

	inky "github.com/foundation/inky-go"
)

// Message makes one email with a plain text part and an HTML part.
func Message(from, to, subject string, result inky.BuildResult) ([]byte, error) {
	var msg bytes.Buffer
	parts := multipart.NewWriter(&msg)

	fmt.Fprintf(&msg, "From: %s\r\n", from)
	fmt.Fprintf(&msg, "To: %s\r\n", to)
	fmt.Fprintf(&msg, "Subject: %s\r\n", mime.QEncoding.Encode("utf-8", subject))
	fmt.Fprintf(&msg, "Date: %s\r\n", time.Now().Format(time.RFC1123Z))
	fmt.Fprintf(&msg, "MIME-Version: 1.0\r\n")
	fmt.Fprintf(&msg, "Content-Type: multipart/alternative; boundary=%s\r\n\r\n", parts.Boundary())

	// The plain text part is first. A mail client shows the last part it can.
	for _, part := range []struct{ contentType, body string }{
		{"text/plain; charset=utf-8", result.Text},
		{"text/html; charset=utf-8", result.HTML},
	} {
		header := textproto.MIMEHeader{}
		header.Set("Content-Type", part.contentType)
		header.Set("Content-Transfer-Encoding", "quoted-printable")

		w, err := parts.CreatePart(header)
		if err != nil {
			return nil, err
		}
		body := quotedprintable.NewWriter(w)
		if _, err := body.Write([]byte(part.body)); err != nil {
			return nil, err
		}
		if err := body.Close(); err != nil {
			return nil, err
		}
	}

	if err := parts.Close(); err != nil {
		return nil, err
	}

	return msg.Bytes(), nil
}
```

```go
result, err := renderer.Render("receipt", data)
if err != nil {
	return err
}

msg, err := mail.Message(
	"Northwind Coffee <orders@northwindcoffee.example>",
	"priya@example.com",
	"Your receipt for order NW-20931",
	result,
)
if err != nil {
	return err
}

host, port := os.Getenv("SMTP_HOST"), os.Getenv("SMTP_PORT") // smtp.example.com, 587
auth := smtp.PlainAuth("", os.Getenv("SMTP_USER"), os.Getenv("SMTP_PASSWORD"), host)

return smtp.SendMail(net.JoinHostPort(host, port), auth, "orders@northwindcoffee.example", []string{"priya@example.com"}, msg)
```

Give both parts. Each mail client then shows the part it can.

Keep the `quoted-printable` lines. SMTP allows 998 bytes in a line, and a built email has longer lines: 2,027 bytes in the receipt of this page. The encoding breaks them into short ones.

With a mail library the two values go to the same two places: in [go-mail](https://github.com/wneessen/go-mail) they are `SetBodyString` for the text and `AddAlternativeString` for the HTML.

### The subject from the template

The subject above is written in Go, and the title of the email is written in the template. To write the text once, read the subject from the built email. Add this to the `mail` package:

```go
var titleTag = regexp.MustCompile(`(?s)<title>(.*?)</title>`)

// SubjectOf reads the subject from the <title> of a built email.
func SubjectOf(email string) string {
	match := titleTag.FindStringSubmatch(email)
	if match == nil {
		return ""
	}

	return html.UnescapeString(match[1])
}
```

Pass `mail.SubjectOf(result.HTML)` as the subject of `mail.Message`.

The `title` attribute of the `<layout>` tag is then the subject line, and it can use the data: `title="Your receipt for order {{ order.number }}"`.

## A theme value from your settings

Some values of the theme belong to the app and not to a file: a brand color that an admin picks, or a color for each customer of a product with many tenants. Pass them as the second argument, and the renderer gives them to Inky as `Variables`:

```go
renderer := mail.NewEmailRenderer(
	"emails/src/emails",
	map[string]string{"primary-color": settings.BrandColor}, // "#0f766e"
)
```

A name is the name of the variable without the `$`. `inky.Variables()` lists them all.

**The theme file wins over `Variables`.** A variable that `theme.scss` sets keeps the value of the file. To let a setting change it, mark the value in the file as a default:

```scss
$primary-color: #6f4e37 !default;
```

The file now gives the color for an app that has no setting, and `Variables` changes it for one that has.

A value in `Variables` is safe to take from a settings screen. Inky accepts one plain CSS value, such as a color, a size or a font list, and refuses anything that could add CSS of its own.

## An email that is not a file

Some emails have a body that a person writes in your app: a newsletter in an admin screen, or a template that each customer edits. The body is then a string in your database. `RenderBody` of the type above puts the layout around it:

```go
result, err := renderer.RenderBody(
	campaign.Body, // "<row><column><h1>Hi {{ first_name }}</h1>...</column></row>"
	campaign.Subject,
	map[string]any{"first_name": subscriber.FirstName, "unsubscribe_url": unsubscribeURL},
)
```

The body can use every Inky component and the same data tags. It gets the theme and the layout of every other email.

**Build only a body that you trust.** A template can name any file that the process can read, for example `<include src="/etc/passwd">`. A body from your own staff is fine. Do not build a body from a visitor or an unknown user this way.

### A part of an email

If another system has the layout and Inky makes only a part of the email, build a fragment. The result has no `<html>`, `<head>` or `<body>`, and it has the styles of the components only, so the text around it keeps its look:

```go
result, err := inky.Build(body, "", &inky.BuildOptions{
	Fragment:         true,
	FrameworkCSSMode: inky.FrameworkCSSComponents,
})
```

The empty string in place of the folder means that Inky reads no files. See [Building a part of an email](bindings.md#build-pipeline).

## With html/template

Your app may already make its HTML with `html/template`, and you may want the same for email: your functions, your translations, your URL helpers.

Do it in this order: **your template engine first, then Inky**. Execute the template to a string of HTML with Inky tags, and build that string:

```go
templates := template.Must(template.ParseGlob("templates/*.inky.tmpl"))

var source bytes.Buffer
if err := templates.ExecuteTemplate(&source, "receipt.inky.tmpl", data); err != nil { // html/template fills in the data
	return err
}

result, err := inky.Build(source.String(), emailsDir, &inky.BuildOptions{PlainText: true})
```

The email file is now a Go template. The Inky tags are the same as before. The data tags are in the syntax of Go, and they read a struct with the fields `Customer`, `Order` and `UnsubscribeURL`. `templates/receipt.inky.tmpl`:

```html
<layout src="../layouts/default.html" title="Your receipt for order {{.Order.Number}}" preheader="Order {{.Order.Number}}: {{.Order.Total}}" unsubscribe_url="{{.UnsubscribeURL}}">
<row>
  <column>
    <h1>Thanks for your order, {{.Customer.Name}}</h1>
    <p>Order {{.Order.Number}} is on its way.</p>
    <data-table>
      <thead>
        <tr><th>Item</th><th class="text-right">Qty</th><th class="text-right">Price</th></tr>
      </thead>
      <tbody>
        {{range .Order.Items}}
        <tr><td>{{.Name}}</td><td class="text-right">{{.Qty}}</td><td class="text-right">{{.Price}}</td></tr>
        {{end}}
        <tr><td colspan="2" class="text-right"><strong>Total</strong></td><td class="text-right"><strong>{{.Order.Total}}</strong></td></tr>
      </tbody>
    </data-table>
    {{if .Order.TrackingURL}}
    <button href="{{.Order.TrackingURL}}">Track the parcel</button>
    {{end}}
  </column>
</row>
```

The layout, the partials and the theme stay Inky files, and `Build` reads them as before.

**Both engines write `{{ ... }}`, and here only one of them reads it.** `html/template` reads every `{{ ... }}` tag of the email file. Inky gets no data, so it reads none. Write the tags of an email file in the syntax of Go. The Inky form `{{ customer.name }}` stops `html/template` with `function "customer" not defined`. A `{% for %}` tag means nothing to `html/template`, so it goes into the email as text.

`html/template` leaves the Inky tags as they are. `<layout>`, `<row>`, `<column>`, `<data-table>` and a `{{range}}` around the rows of a table all come out right. It does two things of its own:

- **It checks each URL.** In an `href`, an address with `http`, `https` or `mailto` passes, and so does a relative one. Another kind, such as `tel:`, comes out as `#ZgotmplZ`. For an address that your own code made, give the value as a `template.URL`.
- **It removes HTML comments.** For content that only Outlook shows, write the `<outlook>` tag of Inky and not a conditional comment.

Use `html/template` and not `text/template`. Only `html/template` escapes the values.

Three rules make this work:

1. **Pass no `Data` to Inky.** `html/template` has filled in the values. If Inky reads the result a second time, a name that a person typed as `{{ something }}` is read as a tag.
2. **Give the layout its values as attributes.** The layout and the partials are not Go templates, so a `{{ ... }}` tag in them is not filled. Pass each value on the `<layout>` tag, where `html/template` fills it:

   ```html
   <layout src="../layouts/default.html" title="Your receipt for order {{.Order.Number}}" unsubscribe_url="{{.UnsubscribeURL}}">
   ```

   The layout hands it to the partial, and the partial uses it as `$unsubscribe_url$`:

   ```html
   <include src="../partials/footer.inky" unsubscribe_url="$unsubscribe_url$">
   ```

   ```html
   <a href="$unsubscribe_url$">Unsubscribe</a>
   ```

3. **Do not turn the order around.** If Inky builds first and `html/template` fills in the data after, the HTML parser moves a `{{range}}` that is around the rows of a table out of the table. The loop is then empty and the row is outside it, so `html/template` stops with `can't evaluate field Name`. There is one way to build first, for an email that goes to many people with the same layout: the loop goes in `<raw>` and the build runs with `InlineCSS` set to false, so the styles stay in a `<style>` block and are not written onto the tags. Example 10 of [inky-example-go](https://github.com/foundation/inky-example-go) shows it with pongo2, with both orders timed.

With these rules the result is the same, byte for byte, as the build with Inky's own data.

## Preview and check

The folder is an Inky project, so the [command line tool](cli.md) works on the same files that your app sends.

**Preview while you write.** In the `emails` folder:

```bash
inky serve
```

This opens a preview that reloads when you save a file. It fills the templates from the sample data in `data/`: `data/receipt.json` goes with `receipt.inky`. Keep one sample file for each email, with the same keys that your Go code gives.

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

**Test that every email builds.** A test that builds each email with its sample data finds a broken template before a customer does. `internal/mail/renderer_test.go`:

```go
package mail

import (
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// The emails folder, from the folder of this test file.
const root = "../../emails"

func TestEmailsBuild(t *testing.T) {
	files, err := filepath.Glob(filepath.Join(root, "src/emails/*.inky"))
	if err != nil || len(files) == 0 {
		t.Fatalf("no emails in %s: %v", root, err)
	}

	renderer := NewEmailRenderer(filepath.Join(root, "src/emails"), nil)

	for _, file := range files {
		name := strings.TrimSuffix(filepath.Base(file), ".inky")

		t.Run(name, func(t *testing.T) {
			sample, err := os.ReadFile(filepath.Join(root, "data", name+".json"))
			if err != nil {
				t.Fatal(err)
			}
			var data map[string]any
			if err := json.Unmarshal(sample, &data); err != nil {
				t.Fatal(err)
			}

			result, err := renderer.Render(name, data)
			if err != nil {
				t.Fatal(err)
			}

			if len(result.Warnings) != 0 {
				t.Errorf("warnings: %q", result.Warnings)
			}
			if strings.Contains(result.HTML, "{{") {
				t.Error("a {{ tag was not filled")
			}
			if result.Text == "" {
				t.Error("no plain text part")
			}
		})
	}
}
```

```bash
go test ./internal/mail/
```

`go test` runs a test in the folder of its package, so the path to `emails` starts there.

## When a build fails

`inky.Build` returns an error when it cannot make the email. When the build itself fails, the error is a `*inky.BuildError`, and its message starts with what is wrong:

- `Failed to load layout`: the layout file is not there. The message has the path that Inky looked at.
- `Failed to include`: a partial is not there.
- `SCSS compilation failed`: an error in the theme or in a Sass block, with the line. Also a name or a value in `Variables` that Inky does not accept.
- `Template merge failed`: an error in a data tag, or a missing parent.

Decide what your app does then. For most emails the right thing is to stop and report: the job fails, your error tracker tells you, and the queue tries again after the fix.

```go
result, err := renderer.Render("receipt", data)
if err != nil {
	var buildErr *inky.BuildError
	if errors.As(err, &buildErr) {
		slog.Error("The receipt email did not build.",
			"reason", buildErr.Message,
			"warnings", buildErr.Warnings,
		)
	}

	return fmt.Errorf("receipt email: %w", err)
}
```

`Warnings` has the notes that the build made before it failed.

Not every error is a `*inky.BuildError`. `Render` of the type above returns a plain error for a name that has no file. `inky.Build` returns an error of `encoding/json` for data that cannot be JSON, such as a channel.

For an email that must go out, such as a password reset, send a plain text message when the build fails. A short text email that arrives is better than a styled one that does not.

There is nothing to check at startup. An app that cannot load `libinky` does not start: on macOS the system stops it with `Library not loaded` before `main` runs. To see in the log which engine a server has, print the version:

```go
log.Printf("Inky %s", inky.Version())
```

## Speed and size

A build is fast. The receipt on this page builds in about 3 milliseconds on a current laptop, so you can build an email for each recipient and need no cache.

Gmail cuts an email off at 102 KB. An email from this page is about 25 KB to 30 KB. If yours gets large, `TrimCSS: true` leaves out the styles of the components that the email does not use. It takes the welcome email from 25 KB to 15 KB.

## Where to go next

- [Component Reference](components.md): every tag with its attributes
- [Style Reference](styles.md): every variable of the theme
- [Data Merging](data-merging.md): the template syntax
- [Language Bindings](bindings.md#go): every function of the Go package
- [Email Client Compatibility](compatibility.md): what works in which mail client
- [inky-example-go](https://github.com/foundation/inky-example-go): eleven runnable examples. `examples/11-howto-app` is the app of this page.
