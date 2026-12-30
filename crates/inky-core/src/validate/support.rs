//! `unsupported-css` and `unsupported-html`: CSS and HTML in the template
//! that major email clients do not support.
//!
//! What is looked for is listed here. Which clients fail it comes from Can I
//! email, through the table in `support_data.rs`.
//!
//! Only what the author wrote is checked: `style` attributes, `<style>`
//! blocks and the tags of the template. The CSS of Inky's own stylesheet and
//! the markup of its components are not.

use regex::Regex;
use std::ops::Range;
use std::sync::LazyLock;

use super::context::SourceContext;
use super::locate::SourceTag;
use super::support_data::{Support, SUPPORT};
use super::Diagnostic;

// --- What is looked for ---

/// One CSS declaration, in lowercase.
struct Declaration {
    property: String,
    value: String,
}

/// How a CSS feature is found in a declaration.
enum Find {
    /// The property is one of these.
    Property(&'static [&'static str]),
    /// The property starts with this.
    PropertyPrefix(&'static str),
    /// The property has one of these keywords as its value.
    Keyword(&'static str, &'static [&'static str]),
    /// The value calls one of these functions.
    Function(&'static [&'static str]),
    /// A check of its own. It gives the name of what it found.
    Other(fn(&Declaration) -> Option<String>),
}

struct CssFeature {
    /// The name of the feature at caniemail.com/features/.
    slug: &'static str,
    find: Find,
    /// What to write in its place. Empty for the rule's general fix.
    fix: &'static str,
}

const fn css(slug: &'static str, find: Find, fix: &'static str) -> CssFeature {
    CssFeature { slug, find, fix }
}

const USE_THE_GRID: &str = "Lay the content out with <row> and <column>.";
const USE_A_FIXED_VALUE: &str = "Write the value it works out to.";
const USE_THE_PHYSICAL_PROPERTY: &str =
    "Use the property that names the side, such as margin-left or padding-top.";

static CSS_FEATURES: &[CssFeature] = &[
    css(
        "css-display-flex",
        Find::Keyword("display", &["flex", "inline-flex"]),
        USE_THE_GRID,
    ),
    css(
        "css-display-grid",
        Find::Keyword("display", &["grid", "inline-grid"]),
        USE_THE_GRID,
    ),
    css(
        "css-flex-direction",
        Find::Property(&["flex-direction"]),
        USE_THE_GRID,
    ),
    css(
        "css-flex-wrap",
        Find::Property(&["flex-wrap"]),
        USE_THE_GRID,
    ),
    css(
        "css-justify-content",
        Find::Property(&["justify-content"]),
        "Use the align attribute or text-align.",
    ),
    css(
        "css-align-items",
        Find::Property(&["align-items"]),
        "Use the valign attribute or vertical-align.",
    ),
    css(
        "css-gap",
        Find::Property(&["gap", "row-gap", "column-gap"]),
        "Use a <spacer> between rows and the gutter of a <column> between columns.",
    ),
    css(
        "css-grid-template",
        Find::PropertyPrefix("grid-template"),
        USE_THE_GRID,
    ),
    css(
        "css-position",
        Find::Keyword("position", &["absolute", "fixed", "relative", "sticky"]),
        "To put content on top of an image, use the background of a <hero>, a <wrapper> or a <column>.",
    ),
    css(
        "css-float",
        Find::Keyword("float", &["left", "right", "inline-start", "inline-end"]),
        "Use the align attribute of a <table> or an <img>, or use columns.",
    ),
    css(
        "css-variables",
        Find::Other(css_variable),
        "Write the value itself. A value that is used in many places belongs in a Sass variable.",
    ),
    css(
        "css-unit-calc",
        Find::Function(&["calc"]),
        USE_A_FIXED_VALUE,
    ),
    css(
        "css-function-clamp",
        Find::Function(&["clamp"]),
        USE_A_FIXED_VALUE,
    ),
    css(
        "css-function-min",
        Find::Function(&["min"]),
        USE_A_FIXED_VALUE,
    ),
    css(
        "css-function-max",
        Find::Function(&["max"]),
        USE_A_FIXED_VALUE,
    ),
    css(
        "css-function-light-dark",
        Find::Function(&["light-dark"]),
        "Write the light color here and the dark one in a prefers-color-scheme media query.",
    ),
    css(
        "css-modern-color",
        Find::Function(&["lch", "oklch", "lab", "oklab"]),
        "Write the color as #rrggbb.",
    ),
    css(
        "css-rgb",
        Find::Other(rgb_without_commas),
        "Separate the numbers with commas: rgb(0, 128, 0). Gmail removes the whole style attribute or <style> block that has the form without commas.",
    ),
    css(
        "css-aspect-ratio",
        Find::Property(&["aspect-ratio"]),
        "Give the element a width and a height.",
    ),
    css(
        "css-object-fit",
        Find::Property(&["object-fit"]),
        "Crop the image file to the shape it is shown in.",
    ),
    css("css-transform", Find::Property(&["transform"]), ""),
    css(
        "css-margin-inline-block",
        Find::Property(&["margin-inline", "margin-block"]),
        USE_THE_PHYSICAL_PROPERTY,
    ),
    css(
        "css-margin-inline-start-end",
        Find::Property(&["margin-inline-start", "margin-inline-end"]),
        USE_THE_PHYSICAL_PROPERTY,
    ),
    css(
        "css-margin-block-start-end",
        Find::Property(&["margin-block-start", "margin-block-end"]),
        USE_THE_PHYSICAL_PROPERTY,
    ),
    css(
        "css-padding-inline-block",
        Find::Property(&["padding-inline", "padding-block"]),
        USE_THE_PHYSICAL_PROPERTY,
    ),
    css(
        "css-padding-inline-start-end",
        Find::Property(&["padding-inline-start", "padding-inline-end"]),
        USE_THE_PHYSICAL_PROPERTY,
    ),
    css(
        "css-padding-block-start-end",
        Find::Property(&["padding-block-start", "padding-block-end"]),
        USE_THE_PHYSICAL_PROPERTY,
    ),
    css(
        "css-inline-size",
        Find::Property(&["inline-size"]),
        "Use width.",
    ),
    css(
        "css-block-inline-size",
        Find::Property(&["block-size"]),
        "Use height.",
    ),
    css(
        "css-inset",
        Find::PropertyPrefix("inset"),
        "Use top, right, bottom and left, in the clients that support position.",
    ),
    css("css-unit-rem", Find::Other(rem_unit), "Use px."),
];

/// An element that clients remove or do not show.
struct HtmlElement {
    slug: &'static str,
    tag: &'static str,
    fix: &'static str,
}

static HTML_ELEMENTS: &[HtmlElement] = &[
    HtmlElement {
        slug: "html-picture",
        tag: "picture",
        fix: "Use one <img>.",
    },
    HtmlElement {
        slug: "html-svg",
        tag: "svg",
        fix: "Save the drawing as a PNG file and use an <img>.",
    },
    HtmlElement {
        slug: "html-audio",
        tag: "audio",
        fix: "Link to the audio file.",
    },
    HtmlElement {
        slug: "html-form",
        tag: "form",
        fix: "Link to a web page that has the form.",
    },
    HtmlElement {
        slug: "html-object",
        tag: "object",
        fix: "Link to the file.",
    },
];

/// The attributes that hold the address of an image: on an `<img>`, a
/// `<video>`, a table cell, and on the components that take an image.
const IMAGE_ATTRIBUTES: &[&str] = &["src", "background", "poster", "image", "icon"];

const USE_ANOTHER_FORMAT: &str = "Use a JPEG, PNG or GIF file.";

/// An image format by the end of its file name: (slug, ending, name).
static IMAGE_FORMATS: &[(&str, &str, &str)] = &[
    ("image-webp", ".webp", "A WebP image"),
    ("image-avif", ".avif", "An AVIF image"),
];

// --- Finding a CSS feature ---

static RE_STRING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""[^"]*"|'[^']*'"#).unwrap());
static RE_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"url\([^)]*\)").unwrap());
static RE_RGB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"rgba?\(([^()]*)\)").unwrap());
static RE_REM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\drem\b").unwrap());

impl Declaration {
    /// Read `property: value`. `None` for text that is not a declaration.
    fn parse(text: &str) -> Option<Self> {
        let (property, value) = text.split_once(':')?;
        let property = property.trim().to_ascii_lowercase();
        let is_name = !property.is_empty()
            && property
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
        if !is_name {
            return None;
        }
        // The text of a string or the address of a file is not CSS to check.
        let value = value.to_ascii_lowercase();
        let value = RE_STRING.replace_all(&value, "''");
        let value = RE_URL.replace_all(&value, "url()");
        let value = value.trim().trim_end_matches("!important").trim();
        Some(Self {
            property,
            value: value.to_string(),
        })
    }

    /// The function of `names` that the value calls. `min(` is not found in
    /// `minmax(`, and `lch(` is not found in `oklch(`.
    fn function(&self, names: &[&'static str]) -> Option<&'static str> {
        names.iter().copied().find(|name| {
            let call = format!("{name}(");
            self.value.match_indices(&call).any(|(at, _)| {
                !self.value[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            })
        })
    }
}

impl Find {
    /// The name of what the declaration uses, when it uses the feature.
    fn name(&self, declaration: &Declaration) -> Option<String> {
        let property = declaration.property.as_str();
        match self {
            Find::Property(names) => names.contains(&property).then(|| property.to_string()),
            Find::PropertyPrefix(prefix) => {
                property.starts_with(prefix).then(|| property.to_string())
            }
            Find::Keyword(name, keywords) => {
                let keyword = declaration.value.split_whitespace().next()?;
                (property == *name && keywords.contains(&keyword))
                    .then(|| format!("{property}: {keyword}"))
            }
            Find::Function(names) => declaration.function(names).map(|name| format!("{name}()")),
            Find::Other(find) => find(declaration),
        }
    }
}

fn css_variable(declaration: &Declaration) -> Option<String> {
    if declaration.property.starts_with("--") {
        return Some(format!("The CSS variable {}", declaration.property));
    }
    declaration.function(&["var"]).map(|_| "var()".to_string())
}

/// `rgb(0 128 0)` and `rgb(0 128 0 / 50%)`.
fn rgb_without_commas(declaration: &Declaration) -> Option<String> {
    RE_RGB
        .captures_iter(&declaration.value)
        .any(|found| {
            let numbers = found[1].trim();
            !numbers.contains(',') && numbers.contains(char::is_whitespace)
        })
        .then(|| "rgb() without commas".to_string())
}

fn rem_unit(declaration: &Declaration) -> Option<String> {
    RE_REM
        .is_match(&declaration.value)
        .then(|| "The rem unit".to_string())
}

// --- Reading CSS ---

/// The declarations of a `style` attribute.
fn inline_declarations(style: &str) -> Vec<Declaration> {
    pieces(style, true)
        .into_iter()
        .filter_map(|piece| Declaration::parse(&style[piece.range]))
        .collect()
}

/// A piece of a stylesheet that may be a declaration.
struct Piece {
    range: Range<usize>,
    /// True inside an `@media` block.
    in_media: bool,
}

static RE_CSS_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());

/// The pieces of a stylesheet that end at a `;` or a `}` and are inside a
/// block: its declarations. What ends at a `{` is a selector or an at-rule.
/// A `style` attribute has no blocks, and each of its pieces counts.
fn pieces(css: &str, in_attribute: bool) -> Vec<Piece> {
    // Each open block: true for `@media`.
    let mut blocks: Vec<bool> = Vec::new();
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut parens = 0usize;
    let mut quote: Option<u8> = None;
    let mut push = |range: Range<usize>, blocks: &[bool]| {
        if (in_attribute || !blocks.is_empty()) && css[range.clone()].contains(':') {
            pieces.push(Piece {
                range,
                in_media: blocks.contains(&true),
            });
        }
    };
    for (at, byte) in css.bytes().enumerate() {
        if let Some(open) = quote {
            if byte == open {
                quote = None;
            }
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'(' => parens += 1,
            b')' => parens = parens.saturating_sub(1),
            b';' if parens == 0 => {
                push(start..at, &blocks);
                start = at + 1;
            }
            b'{' if parens == 0 && !in_attribute => {
                let at_rule = css[start..at].trim_start().to_ascii_lowercase();
                blocks.push(at_rule.starts_with("@media"));
                start = at + 1;
            }
            b'}' if parens == 0 && !in_attribute => {
                push(start..at, &blocks);
                blocks.pop();
                start = at + 1;
            }
            _ => {}
        }
    }
    push(start..css.len(), &blocks);
    pieces
}

/// The declarations of a `<style>` block, each with where it starts.
fn block_declarations(css: &str) -> Vec<(usize, Declaration, bool)> {
    // A comment becomes spaces, so that the positions stay the same.
    let css = RE_CSS_COMMENT.replace_all(css, |found: &regex::Captures| " ".repeat(found[0].len()));
    pieces(&css, false)
        .into_iter()
        .filter_map(|piece| {
            let text = &css[piece.range.clone()];
            let indent = text.len() - text.trim_start().len();
            let declaration = Declaration::parse(text)?;
            Some((piece.range.start + indent, declaration, piece.in_media))
        })
        .collect()
}

// --- Where things are ---

/// The conditional comment that keeps content from Outlook for Windows.
const NOT_MSO_COMMENT: &str = r"<!--\[if\s+!mso\]>\s*<!--\s*-*>.*?<!--\s*<!\[endif\]-->";

/// A `<style>` block, or a comment or `<raw>` block that may hold one.
static RE_STYLE_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<!--.*?-->|<raw(?:\s[^>]*)?>.*?</raw\s*>|<style(?:\s[^>]*)?>(.*?)</style\s*>")
        .unwrap()
});

/// The parts of the template that Outlook for Windows does not get.
struct NotOutlook(Vec<Range<usize>>);

impl NotOutlook {
    /// `tag` is the name of the `<not-outlook>` component.
    fn of(source: &str, tag: &str) -> Self {
        let tag = regex::escape(tag);
        let blocks = Regex::new(&format!(
            r"(?is)<{tag}(?:\s[^>]*)?>.*?</{tag}\s*>|{NOT_MSO_COMMENT}"
        ));
        match blocks {
            Ok(blocks) => Self(
                blocks
                    .find_iter(source)
                    .map(|found| found.range())
                    .collect(),
            ),
            Err(_) => Self(Vec::new()),
        }
    }

    fn has(&self, offset: usize) -> bool {
        self.0.iter().any(|range| range.contains(&offset))
    }
}

// --- The findings ---

fn support(slug: &str) -> Option<&'static Support> {
    SUPPORT.iter().find(|support| support.slug == slug)
}

/// The clients that fail a feature, as a phrase. `None` when every client
/// that gets the content supports it.
fn failing_clients(slug: &str, outlook_for_windows_gets_it: bool) -> Option<String> {
    let support = support(slug)?;
    let clients = if outlook_for_windows_gets_it {
        support.fails
    } else {
        support.fails_past_outlook_windows
    };
    match clients {
        [] => None,
        [one] => Some(one.to_string()),
        [first @ .., last] => Some(format!("{} and {last}", first.join(", "))),
    }
}

fn finding(rule: &'static str, name: &str, clients: &str, more: usize, fix: &str) -> Diagnostic {
    let again = match more {
        0 => String::new(),
        n => format!(" ({n} more in this <style> block)"),
    };
    let diagnostic =
        Diagnostic::warning(rule, format!("{name} is not supported in {clients}{again}"));
    if fix.is_empty() {
        diagnostic
    } else {
        diagnostic.with_fix(fix)
    }
}

pub(crate) fn check_unsupported_css(ctx: &SourceContext) -> Vec<Diagnostic> {
    let index = ctx.template.index();
    let source = index.source();
    let not_outlook = NotOutlook::of(source, &ctx.config.components.not_outlook);
    // A finding with where it starts, to report them in template order.
    let mut found: Vec<(usize, Diagnostic)> = Vec::new();

    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        let Some(style) = tag.attr("style") else {
            continue;
        };
        let declarations = inline_declarations(style);
        let gets_it = !not_outlook.has(tag.span.start);
        for feature in CSS_FEATURES {
            let Some(name) = declarations.iter().find_map(|d| feature.find.name(d)) else {
                continue;
            };
            if let Some(clients) = failing_clients(feature.slug, gets_it) {
                let diagnostic = finding("unsupported-css", &name, &clients, 0, feature.fix);
                found.push((tag.span.start, diagnostic.at_tag(index, tag)));
            }
        }
    }

    for block in RE_STYLE_BLOCK.captures_iter(source) {
        let Some(content) = block.get(1) else {
            continue;
        };
        let declarations = block_declarations(content.as_str());
        let block_gets_it = !not_outlook.has(content.start());
        for feature in CSS_FEATURES {
            // The uses that a client fails: where, the name, the clients.
            let uses: Vec<(usize, String, String)> = declarations
                .iter()
                .filter_map(|(at, declaration, in_media)| {
                    let name = feature.find.name(declaration)?;
                    // Outlook for Windows does not read a media query.
                    let clients = failing_clients(feature.slug, block_gets_it && !in_media)?;
                    Some((*at, name, clients))
                })
                .collect();
            let Some((at, name, clients)) = uses.first() else {
                continue;
            };
            let offset = content.start() + at;
            let text = content.as_str()[*at..]
                .split([';', '}'])
                .next()
                .unwrap_or("");
            let diagnostic = finding(
                "unsupported-css",
                name,
                clients,
                uses.len() - 1,
                feature.fix,
            )
            .at_offset(index, offset, text);
            found.push((offset, diagnostic));
        }
    }

    found.sort_by_key(|(offset, _)| *offset);
    found
        .into_iter()
        .map(|(_, diagnostic)| diagnostic)
        .collect()
}

pub(crate) fn check_unsupported_html(ctx: &SourceContext) -> Vec<Diagnostic> {
    let index = ctx.template.index();
    let not_outlook = NotOutlook::of(index.source(), &ctx.config.components.not_outlook);
    let mut diags = Vec::new();
    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        let gets_it = !not_outlook.has(tag.span.start);
        let mut report = |slug: &str, name: &str, fix: &str| {
            if let Some(clients) = failing_clients(slug, gets_it) {
                diags.push(finding("unsupported-html", name, &clients, 0, fix).at_tag(index, tag));
            }
        };
        if let Some(element) = HTML_ELEMENTS.iter().find(|e| e.tag == tag.name) {
            report(element.slug, &format!("<{}>", element.tag), element.fix);
        }
        if let Some((slug, name, fix)) = image_format(tag) {
            report(slug, name, fix);
        }
    }
    diags
}

/// The image format of a tag that clients do not show: (slug, name, fix).
fn image_format(tag: &SourceTag) -> Option<(&'static str, &'static str, &'static str)> {
    IMAGE_ATTRIBUTES.iter().find_map(|attribute| {
        let address = tag.attr(attribute)?.trim().to_ascii_lowercase();
        if address.starts_with("data:image/") {
            return Some((
                "image-base64",
                "An image written into the markup as base64",
                "Put the image on a server and link to it.",
            ));
        }
        let file = address.split(['?', '#']).next().unwrap_or("");
        IMAGE_FORMATS
            .iter()
            .find(|(_, ending, _)| file.ends_with(ending))
            .map(|(slug, _, name)| (*slug, *name, USE_ANOTHER_FORMAT))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A feature whose slug is not in the table would never be reported.
    #[test]
    fn every_feature_is_in_the_table_of_clients() {
        let slugs = CSS_FEATURES
            .iter()
            .map(|feature| feature.slug)
            .chain(HTML_ELEMENTS.iter().map(|element| element.slug))
            .chain(IMAGE_FORMATS.iter().map(|(slug, _, _)| *slug))
            .chain(["image-base64"]);
        for slug in slugs {
            assert!(support(slug).is_some(), "{slug} is not in support_data.rs");
        }
    }

    /// A row of the table that nothing looks for is data nobody reads.
    #[test]
    fn every_row_of_the_table_is_looked_for() {
        for row in SUPPORT {
            let used = CSS_FEATURES.iter().any(|f| f.slug == row.slug)
                || HTML_ELEMENTS.iter().any(|e| e.slug == row.slug)
                || IMAGE_FORMATS.iter().any(|(slug, _, _)| *slug == row.slug)
                || row.slug == "image-base64";
            assert!(used, "nothing looks for {}", row.slug);
        }
    }

    #[test]
    fn a_declaration_is_read_in_lowercase_without_important() {
        let d = Declaration::parse(" Display : FLEX !important ").unwrap();
        assert_eq!((d.property.as_str(), d.value.as_str()), ("display", "flex"));
        assert!(Declaration::parse(".a .b:hover").is_none());
        assert!(Declaration::parse("no colon").is_none());
    }

    #[test]
    fn a_semicolon_inside_a_url_does_not_end_a_declaration() {
        let found = inline_declarations("background: url(data:image/png;base64,AAAA); gap: 4px");
        let properties: Vec<_> = found.iter().map(|d| d.property.as_str()).collect();
        assert_eq!(properties, vec!["background", "gap"]);
    }

    #[test]
    fn a_style_block_gives_its_declarations_and_not_its_selectors() {
        let css = "a:hover { color: red; gap: 1px } @media (max-width: 9px) { .b { float: left } }";
        let found: Vec<_> = block_declarations(css)
            .into_iter()
            .map(|(at, d, in_media)| (&css[at..at + 3], d.property, in_media))
            .collect();
        assert_eq!(
            found,
            vec![
                ("col", "color".to_string(), false),
                ("gap", "gap".to_string(), false),
                ("flo", "float".to_string(), true),
            ]
        );
    }
}
