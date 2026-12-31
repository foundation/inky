# Example emails

Six emails of one roaster, Northwind Coffee, built with Inky. They are one Inky project: one layout, one theme, three partials that the emails share, and a data file for each email.

They are made for the Inky site, which shows each email next to the code that made it.

| Email | What it shows |
|-------|---------------|
| [Welcome](src/emails/welcome.inky) | One button, a callout, three steps in columns, a quote |
| [Receipt](src/emails/receipt.inky) | A data table with a row for each item of the data, a badge, a button that shows only with a tracking link |
| [Newsletter](src/emails/newsletter.inky) | A photo band with text on it, cards, columns from the data, a row of social links |
| [Event invitation](src/emails/invitation.inky) | A photo, a callout with columns in it, a link that is different in Outlook, an accordion |
| [Password reset](src/emails/password-reset.inky) | A code box, an alert, a table with a heading in each row |
| [Service notice](src/emails/service-notice.inky) | Two dates in a callout, an alert, a table from the data, a small code box, two buttons side by side |

## Build them

```sh
cd examples/emails
inky build --strict
```

The emails are then in `dist/`, each as HTML and as plain text. With `--strict` a warning makes the build fail. Two more checks:

```sh
inky validate src/emails --strict
inky spam-check src/emails
```

To work on one with a live preview: `inky serve`.

## What is where

```
inky.config.json        where the emails, the data and the output are
examples.json           the list of the emails, for the site
data/                   one JSON file for each email, with the same name
src/emails/             the six emails
src/layouts/default.html   the page around every email
src/partials/           the header, the footer and the line between two parts
src/styles/theme.scss   the look of Northwind Coffee
```

## Things to copy

- **One layout.** Each email starts with `<layout src="../layouts/default.html" title="…" preheader="…">` and holds only its own content.
- **A theme, not styles in the emails.** `theme.scss` sets variables of Inky's stylesheet: the colors, the sizes of the headings, the space at the sides, and the radius and the border of the components. No email has a style of its own, apart from the white text on the photo of the newsletter. A few rules at the end of the theme do what has no variable.
- **Space from spacers.** The space above the first heading and between the parts is a `<spacer>`, with one height for a phone and one for a wide screen: `<spacer sm="28" lg="40">`. No margin is used for it.
- **Data.** `{{ customer.first_name }}` takes a value from the data file. `{% for item in order.items %}` writes a row for each item, and `{% if order.tracking_url %}` leaves a part out. The newsletter writes a column for each coffee in the same way.
- **Headings in order.** No email jumps over a level: an `h3` comes under an `h2`. A label such as "Ship to" is bold text, not a heading.
- **Dark mode.** The emails need nothing for it. The theme sets the dark colors, warm ones in place of Inky's grays, and four rules for what the variables do not reach.
- **A photo with text on it.** The newsletter puts the photo on a column: `<column background="…" bg-color="…">`. It gets narrower on a phone and has a fallback for Outlook.
- **Only the CSS in use.** `trim_css` in `inky.config.json` leaves out the rules for components an email does not have. Each email is about 9 KB smaller for it.

## The pictures

The emails use five pictures. They are not in this repository: the site serves them from `https://foundationcss.com/inky/examples/img/`. `examples.json` lists each one with its size.

## The check

`crates/inky-core/tests/examples.rs` builds every email with its data on each push. It fails when an email has a warning or a spam finding, when a value of the data is not filled, when a style block is too large for Gmail, and when `examples.json` does not match the files.
