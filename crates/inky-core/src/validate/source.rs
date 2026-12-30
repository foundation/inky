use regex::Regex;
use scraper::{Html, Selector};
use std::sync::LazyLock;

use super::context::SourceContext;
use super::locate::{SourceIndex, Target};
use super::Diagnostic;
use crate::components::{names_of, Role};
use crate::migrate::{BUTTON_CORNER_CLASSES, V1_ATTRS, V1_TAGS};

const MIGRATE_HINT: &str = "or run `inky migrate`";

// --- v1 syntax detection ---

pub(crate) fn check_v1_syntax(ctx: &SourceContext) -> Vec<Diagnostic> {
    let index = ctx.template.index();
    let mut diags = Vec::new();
    let mut warn = |tag, message: &str, fix: String| {
        diags.push(
            Diagnostic::warning(
                "v1-syntax",
                format!("{message} is v1 syntax — {fix}, {MIGRATE_HINT}"),
            )
            .with_fix(format!(
                "{}{}, {MIGRATE_HINT}.",
                fix[..1].to_uppercase(),
                &fix[1..]
            ))
            .at_tag(index, tag),
        );
    };

    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        // The attribute list names the v2 tag, so read a v1 tag as its v2 name.
        let renamed = V1_TAGS.iter().find(|(old, _)| tag.name == *old);
        if let Some((old, new)) = renamed {
            warn(
                tag,
                &format!("<{old}>"),
                format!("rename the tag to <{new}>"),
            );
        }
        let v2_name = renamed.map_or(tag.name.as_str(), |(_, new)| new);

        for (_, old, new) in V1_ATTRS.iter().filter(|(on, _, _)| *on == v2_name) {
            if tag.attrs.iter().any(|(n, v)| n == old && v.is_some()) {
                warn(
                    tag,
                    &format!(r#"<{} {old}="...">"#, tag.name),
                    format!(r#"rename the attribute to {new}="...""#),
                );
            }
        }

        if v2_name == ctx.config.components.button {
            let classes = tag.attr("class").unwrap_or_default();
            for class in classes.split_whitespace() {
                if BUTTON_CORNER_CLASSES.contains(&class.to_lowercase().as_str()) {
                    warn(
                        tag,
                        &format!(r#"<{} class="{class}">"#, tag.name),
                        "take the class off and set the variable $button-radius in the theme, \
                         which every button takes"
                            .to_string(),
                    );
                }
            }
        }
    }

    diags
}

// --- Tags that do not exist ---

/// HTML elements, including obsolete ones that email still uses, and the SVG
/// and MathML elements most likely to appear in a template.
const HTML_ELEMENTS: &[&str] = &[
    "a",
    "abbr",
    "acronym",
    "address",
    "area",
    "article",
    "aside",
    "audio",
    "b",
    "base",
    "bdi",
    "bdo",
    "big",
    "blockquote",
    "body",
    "br",
    "button",
    "canvas",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "data",
    "datalist",
    "dd",
    "del",
    "details",
    "dfn",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "fieldset",
    "figcaption",
    "figure",
    "font",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hgroup",
    "hr",
    "html",
    "i",
    "iframe",
    "img",
    "input",
    "ins",
    "kbd",
    "label",
    "legend",
    "li",
    "link",
    "main",
    "map",
    "mark",
    "marquee",
    "menu",
    "meta",
    "meter",
    "nav",
    "nobr",
    "noscript",
    "object",
    "ol",
    "optgroup",
    "option",
    "output",
    "p",
    "param",
    "picture",
    "pre",
    "progress",
    "q",
    "rp",
    "rt",
    "ruby",
    "s",
    "samp",
    "script",
    "search",
    "section",
    "select",
    "slot",
    "small",
    "source",
    "span",
    "strike",
    "strong",
    "style",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "template",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "time",
    "title",
    "tr",
    "track",
    "tt",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
    // SVG and MathML
    "svg",
    "g",
    "path",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "rect",
    "defs",
    "use",
    "text",
    "tspan",
    "lineargradient",
    "radialgradient",
    "stop",
    "clippath",
    "mask",
    "symbol",
    "math",
];

/// True when a tag name is a standard HTML element. A component with such
/// a name takes the element over.
pub(crate) fn is_html_element(name: &str) -> bool {
    HTML_ELEMENTS.contains(&name)
}

/// Tags the build pipeline handles before or outside the component transform.
const PIPELINE_TAGS: &[&str] = &["raw", "layout", "yield", "include"];

/// Elements that are no longer in the HTML standard. An old email can still
/// have them, and a browser still knows them.
const OBSOLETE_ELEMENTS: &[&str] = &[
    "applet",
    "basefont",
    "bgsound",
    "blink",
    "isindex",
    "keygen",
    "listing",
    "menuitem",
    "multicol",
    "nextid",
    "noembed",
    "noframes",
    "plaintext",
    "rb",
    "rtc",
    "xmp",
];

/// Places where `<name` is not an HTML tag to check: a template tag
/// (`{% if a<b %}`), and SVG or MathML, which have their own elements.
static RE_NOT_HTML: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<%.*?%>|\{%.*?%\}|\{\{.*?\}\}|<svg[\s>].*?</svg\s*>|<math[\s>].*?</math\s*>")
        .unwrap()
});

pub(crate) fn check_unknown_tag(ctx: &SourceContext) -> Vec<Diagnostic> {
    let (index, config) = (ctx.template.index(), ctx.config);
    let mut components: Vec<&str> = config.components.all_tags();
    components.extend(names_of(Role::Image, &config.components));

    let not_html: Vec<std::ops::Range<usize>> = RE_NOT_HTML
        .find_iter(index.source())
        .map(|m| m.range())
        .collect();

    let mut diags = Vec::new();
    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        let name = tag.name.as_str();
        if components.contains(&name)
            || HTML_ELEMENTS.contains(&name)
            || OBSOLETE_ELEMENTS.contains(&name)
            || PIPELINE_TAGS.contains(&name)
            || name.starts_with("ink-")
            || !name_ends_as_a_tag(index, tag)
            // The opening `<svg>` or `<math>` tag itself starts its range.
            || not_html
                .iter()
                .any(|range| range.start < tag.span.start && tag.span.start < range.end)
        {
            continue;
        }
        let near = nearest_name(name, &components);
        // A name with a hyphen is a custom element (`<amp-img>`,
        // `<mj-section>`), unless it is close to a component's name.
        if name.contains('-') && near.is_none() {
            continue;
        }
        let mut diagnostic = Diagnostic::warning(
            "unknown-tag",
            format!(
                "<{name}> is not an HTML element or an Inky component — it is passed through unchanged"
            ),
        )
        .at_tag(index, tag);
        if let Some(near) = near {
            diagnostic = diagnostic.with_fix(format!("Did you mean <{near}>?"));
        }
        diags.push(diagnostic);
    }
    diags
}

/// True when the name is followed by a space, `/` or `>`, as a tag's name
/// is. The scanner stops a name at other characters, so this is false for
/// `<v:rect>` and `<o:p>` (a namespace), and for text that only looks like a
/// tag, such as the address in `Ada <ada@example.com>`.
fn name_ends_as_a_tag(index: &SourceIndex, tag: &super::locate::SourceTag) -> bool {
    index
        .after_name(tag)
        .chars()
        .next()
        .is_some_and(|c| c.is_whitespace() || c == '/' || c == '>')
}

/// The name closest to a misspelled one, when it is close enough to be a
/// likely typo.
pub(super) fn nearest_name<'a>(name: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let limit = if name.chars().count() <= 4 { 1 } else { 2 };
    crate::suggest::nearest(name, candidates, limit)
}

// --- Column sizes ---

pub(crate) fn check_column_size(ctx: &SourceContext) -> Vec<Diagnostic> {
    let (index, config) = (ctx.template.index(), ctx.config);
    let grid = config.column_count;
    let columns = names_of(Role::Column, &config.components);
    let mut diags = Vec::new();
    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        if !columns.contains(&tag.name.as_str()) {
            continue;
        }
        for attr in ["sm", "lg", "small", "large"] {
            let Some(value) = tag.attr(attr) else {
                continue;
            };
            // A value that a template fills in later cannot be checked here
            // (`{{ n }}`, `{% if %}`, `<%= n %>`, `*|N|*`, `${n}`, `[[n]]`),
            // and neither can an attribute with no value.
            if value.trim().is_empty() || value.contains(['{', '<', '|', '$', '#', '*', '[', '%']) {
                continue;
            }
            let problem = match value.trim().parse::<u32>() {
                Ok(0) => Some("is 0".to_string()),
                Ok(size) if size > grid => Some(format!("is larger than the {grid}-column grid")),
                Ok(_) => None,
                Err(_) => Some("is not a whole number".to_string()),
            };
            if let Some(problem) = problem {
                diags.push(
                    Diagnostic::warning("column-size", format!(r#"{attr}="{value}" {problem}"#))
                        .with_fix(format!("Use a whole number between 1 and {grid}."))
                        .at_tag(index, tag),
                );
            }
        }
    }
    diags
}

// --- Source-level checks ---

pub(crate) fn check_missing_container(ctx: &SourceContext) -> Vec<Diagnostic> {
    let tag = &ctx.config.components.container;
    let doc = ctx.whole().doc_without_raw();
    if has_its_own_layout(doc, &ctx.config.components) {
        return vec![];
    }
    if let Ok(sel) = Selector::parse(tag) {
        if doc.select(&sel).next().is_none() {
            return vec![Diagnostic::warning(
                "missing-container",
                format!(
                    "No <{}> element found — email content won't be centered",
                    tag
                ),
            )];
        }
    }
    vec![]
}

/// True when the page has a layout table that the author wrote: a host puts
/// Inky tags into a page of its own, and that table sets the width of the
/// email as a `<container>` does.
///
/// Two tables are not a layout: `table.body`, the page table of an Inky
/// email, which is as wide as the window, and a table inside a component,
/// which is content.
fn has_its_own_layout(doc: &Html, names: &crate::config::ComponentNames) -> bool {
    let components = names.all_tags();
    let tables = Selector::parse("table").unwrap();
    doc.select(&tables).any(|table| {
        let is_page_table = table.value().classes().any(|class| class == "body");
        let in_a_component = table.ancestors().any(|node| {
            node.value()
                .as_element()
                .is_some_and(|el| components.contains(&el.name()))
        });
        !is_page_table && !in_a_component
    })
}

/// Run `check` on every element with the given tag name, in document order,
/// and give each finding the element's place for the position lookup.
fn each_element(
    doc: &Html,
    tag: &str,
    mut check: impl FnMut(usize, scraper::ElementRef) -> Option<Diagnostic>,
) -> Vec<Diagnostic> {
    let Ok(sel) = Selector::parse(tag) else {
        return vec![];
    };
    let elements: Vec<_> = doc.select(&sel).collect();
    let total = elements.len();
    elements
        .into_iter()
        .enumerate()
        .filter_map(|(i, el)| check(i, el).map(|d| d.at(Target::Tag(tag.to_string()), i, total)))
        .collect()
}

/// Like [`each_element`], for every Inky component with the given tag name.
/// A tag inside `<raw>` is not a component, and the position lookup has to
/// pass over it too.
fn each_component(
    ctx: &SourceContext,
    tag: &str,
    check: impl FnMut(usize, scraper::ElementRef) -> Option<Diagnostic>,
) -> Vec<Diagnostic> {
    let mut diagnostics = each_element(ctx.template.doc_without_raw(), tag, check);
    for diagnostic in &mut diagnostics {
        if let Some(anchor) = &mut diagnostic.anchor {
            anchor.outside_raw = true;
        }
    }
    diagnostics
}

/// Like [`each_element`], for every element of the template that has an
/// `href` attribute.
fn each_link(
    ctx: &SourceContext,
    mut check: impl FnMut(usize, &str) -> Option<Diagnostic>,
) -> Vec<Diagnostic> {
    let doc = ctx.template.doc();
    let sel = Selector::parse("[href]").unwrap();
    let elements: Vec<_> = doc.select(&sel).collect();
    let total = elements.len();
    elements
        .into_iter()
        .enumerate()
        .filter_map(|(i, el)| {
            let href = el.value().attr("href")?;
            check(i, href).map(|d| d.at(Target::HasAttr("href"), i, total))
        })
        .collect()
}

pub(crate) fn check_button_no_href(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_component(ctx, &ctx.config.components.button, |i, el| {
        if el.value().attr("href").is_some() {
            return None;
        }
        let text = el.text().collect::<String>();
        let snippet = crate::validate::truncate_snippet(&text, 40);
        Some(Diagnostic::error(
            "button-no-href",
            format!("Button #{} missing href attribute: \"{}\"", i + 1, snippet),
        ))
    })
}

pub(crate) fn check_missing_alt(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_element(ctx.template.doc(), "img", |_, el| {
        el.value().attr("alt").is_none().then(|| {
            Diagnostic::warning(
                "missing-alt",
                "Image missing alt text — hurts accessibility and shows broken icon when images are blocked",
            )
        })
    })
}

pub(crate) fn check_missing_lang(ctx: &SourceContext) -> Vec<Diagnostic> {
    let whole = ctx.whole();
    let index = whole.index();
    // A template without a page has no language to set: the `<html>` tag is
    // in another system's page.
    let Some(tag) = index
        .tags
        .iter()
        .find(|tag| !tag.in_raw && tag.name == "html")
    else {
        return vec![];
    };
    if tag.attr("lang").is_some_and(|lang| !lang.trim().is_empty()) {
        return vec![];
    }
    let finding = Diagnostic::warning(
        "missing-lang",
        "<html> has no lang attribute — a screen reader cannot tell which language to read the email in",
    );
    // A tag of the layout has no place in the template.
    if std::ptr::eq(whole, &ctx.template) {
        vec![finding.at_tag(index, tag)]
    } else {
        vec![finding]
    }
}

pub(crate) fn check_missing_preheader(ctx: &SourceContext) -> Vec<Diagnostic> {
    let whole = ctx.whole();
    let index = whole.index();
    let lower = whole.html().to_lowercase();
    let names = names_of(Role::Preheader, &ctx.config.components);
    let has_preheader = lower.contains("preheader")
        || lower.contains("preview-text")
        || lower.contains("previewtext")
        || index
            .tags
            .iter()
            .any(|tag| !tag.in_raw && names.contains(&tag.name.as_str()));

    if !has_preheader {
        vec![Diagnostic::warning(
            "missing-preheader",
            "No preheader text found — inbox preview will show first visible content instead",
        )]
    } else {
        vec![]
    }
}

pub(crate) fn check_video_no_src(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_component(ctx, &ctx.config.components.video, |i, el| {
        el.value().attr("src").is_none().then(|| {
            Diagnostic::error(
                "video-no-src",
                format!(
                    "<video> #{} missing src attribute — no video source to play",
                    i + 1
                ),
            )
        })
    })
}

pub(crate) fn check_hero_no_background(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_component(ctx, &ctx.config.components.hero, |i, el| {
        el.value()
            .attr("background")
            .is_none_or(|v| v.is_empty())
            .then(|| {
                Diagnostic::warning(
                    "hero-no-background",
                    format!(
                        "<hero> #{} missing background attribute — section will have no background image",
                        i + 1
                    ),
                )
            })
    })
}

/// A color attribute whose value is not a CSS color. The component writes
/// the value into a style as it is, so `color="success"` gives a
/// declaration that every client drops. A value that a template tag or an
/// include variable fills in is not known yet, and is not checked.
pub(crate) fn check_invalid_color(ctx: &SourceContext) -> Vec<Diagnostic> {
    use crate::components::{ValueKind, COMPONENTS};

    let names = &ctx.config.components;
    let mut found = Vec::new();
    for def in COMPONENTS {
        let colors: Vec<&str> = def
            .attributes
            .iter()
            .filter(|attribute| attribute.value == ValueKind::Color)
            .map(|attribute| attribute.name)
            .collect();
        if colors.is_empty() {
            continue;
        }
        let mut tags = vec![def.tag(names)];
        tags.extend(def.alias_names(names));
        for tag in tags {
            found.extend(each_component(ctx, tag, |_, el| {
                colors.iter().find_map(|name| {
                    let value = el.value().attr(name)?;
                    let filled_in_later = ["{{", "{%", "<%", "$"]
                        .iter()
                        .any(|mark| value.contains(mark));
                    if value.trim().is_empty()
                        || filled_in_later
                        || crate::color::is_css_color(value)
                    {
                        return None;
                    }
                    Some(Diagnostic::warning(
                        "invalid-color",
                        format!(
                            "<{tag} {name}=\"{value}\"> is not a CSS color — the value is written into the email as it is"
                        ),
                    ))
                })
            }));
        }
    }
    found
}

pub(crate) fn check_social_link_no_platform(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_component(ctx, &ctx.config.components.social_link, |i, el| {
        el.value()
            .attr("platform")
            .is_none_or(|v| v.is_empty())
            .then(|| {
                Diagnostic::warning(
                    "social-link-no-platform",
                    format!(
                        "<social-link> #{} missing platform attribute — no icon or color will be applied",
                        i + 1
                    ),
                )
            })
    })
}

pub(crate) fn check_generic_link_text(ctx: &SourceContext) -> Vec<Diagnostic> {
    let generic_phrases = ["click here", "learn more", "read more", "here", "link"];
    each_element(ctx.template.doc(), "a", |_, el| {
        let text: String = el.text().collect();
        let trimmed = text.trim().to_lowercase();
        generic_phrases.contains(&trimmed.as_str()).then(|| {
            Diagnostic::warning(
                "generic-link-text",
                format!(
                    "Link text \"{}\" is generic — use descriptive text for accessibility and spam filtering",
                    text.trim()
                ),
            )
        })
    })
}

pub(crate) fn check_insecure_link(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_link(ctx, |_, href| {
        let lower = href.to_lowercase();
        let insecure = lower.starts_with("http://")
            && !lower.starts_with("http://localhost")
            && !lower.starts_with("http://127.0.0.1");
        insecure.then(|| {
            Diagnostic::warning(
                "insecure-link",
                "Link uses http:// — use https:// for security and deliverability",
            )
        })
    })
}

pub(crate) fn check_empty_link(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_link(ctx, |i, href| {
        let trimmed = href.trim();
        if trimmed.is_empty() {
            Some(Diagnostic::error(
                "empty-link",
                format!("Link #{} has an empty href", i + 1),
            ))
        } else if trimmed == "#" {
            Some(Diagnostic::warning(
                "empty-link",
                format!("Link #{} has a placeholder href (#)", i + 1),
            ))
        } else {
            None
        }
    })
}

static RE_SHORTLINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)https?://(www\.)?(youtu\.be|bit\.ly|t\.co|goo\.gl|tinyurl\.com|ow\.ly|is\.gd|buff\.ly)",
    )
    .unwrap()
});

pub(crate) fn check_bad_shortlink(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_link(ctx, |i, href| {
        let caps = RE_SHORTLINK.captures(href)?;
        let domain = caps.get(2).unwrap().as_str();
        Some(Diagnostic::warning(
            "bad-shortlink",
            format!(
                "Link #{} uses URL shortener {} — short links hurt deliverability and are often flagged as spam",
                i + 1,
                domain
            ),
        ))
    })
}

pub(crate) fn check_mailto_in_button(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_component(ctx, &ctx.config.components.button, |i, el| {
        let href = el.value().attr("href")?;
        href.trim().to_lowercase().starts_with("mailto:").then(|| {
            Diagnostic::warning(
                "mailto-in-button",
                format!(
                    "Button #{} uses a mailto: link — this may not work well as a button in all email clients",
                    i + 1
                ),
            )
        })
    })
}

pub(crate) fn check_generic_alt(ctx: &SourceContext) -> Vec<Diagnostic> {
    let generic_terms = [
        "image",
        "img",
        "logo",
        "banner",
        "photo",
        "picture",
        "icon",
        "graphic",
        "screenshot",
    ];
    each_element(ctx.template.doc(), "img", |_, el| {
        let alt = el.value().attr("alt")?;
        let trimmed = alt.trim();
        let lower = trimmed.to_lowercase();
        (generic_terms.contains(&lower.as_str()) || trimmed.len() == 1).then(|| {
            Diagnostic::warning(
                "generic-alt",
                format!(
                    "Image alt text \"{}\" is generic or a single character — use descriptive alt text for accessibility",
                    trimmed
                ),
            )
        })
    })
}

pub(crate) fn check_img_no_width(ctx: &SourceContext) -> Vec<Diagnostic> {
    each_element(ctx.template.doc(), "img", |_, el| {
        el.value().attr("width").is_none().then(|| {
            Diagnostic::warning(
                "img-no-width",
                "Image missing width attribute — may break layout in Outlook",
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::validate::{
        validate_output, validate_source, validate_source_assembled, ValidateOptions,
    };

    fn default_config() -> Config {
        Config::default()
    }

    fn run(check: fn(&SourceContext) -> Vec<Diagnostic>, html: &str) -> Vec<Diagnostic> {
        let config = Config::default();
        check(&SourceContext::new(html, None, &config))
    }

    // --- v1 syntax detection ---

    #[test]
    fn test_v1_syntax_columns_plural() {
        let html = "<columns>content</columns>";
        let diags = run(check_v1_syntax, html);
        assert!(diags.iter().any(|d| d.rule == "v1-syntax"));
    }

    #[test]
    fn a_corner_class_on_a_button_is_v1_syntax() {
        for class in ["radius", "rounded"] {
            let html = format!(r##"<button class="large {class}" href="#">Go</button>"##);
            let diags = run(check_v1_syntax, &html);
            assert_eq!(diags.len(), 1, "{class}: {diags:?}");
            assert!(diags[0].message.contains(class), "{}", diags[0].message);
            assert!(
                diags[0].message.contains("$button-radius"),
                "{}",
                diags[0].message
            );
        }
        // The class is a class of the author's own on another tag.
        let diags = run(check_v1_syntax, r#"<callout class="radius">Hi</callout>"#);
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn test_v1_syntax_h_line() {
        let html = "<h-line></h-line>";
        let diags = run(check_v1_syntax, html);
        assert!(diags
            .iter()
            .any(|d| d.rule == "v1-syntax" && d.message.contains("h-line")));
    }

    #[test]
    fn test_v1_syntax_large_attr() {
        let html = r#"<column large="8">content</column>"#;
        let diags = run(check_v1_syntax, html);
        assert!(diags
            .iter()
            .any(|d| d.rule == "v1-syntax" && d.message.contains("large")));
    }

    #[test]
    fn test_v1_syntax_small_attr() {
        let html = r#"<column small="6">content</column>"#;
        let diags = run(check_v1_syntax, html);
        assert!(diags
            .iter()
            .any(|d| d.rule == "v1-syntax" && d.message.contains("small")));
    }

    #[test]
    fn test_v1_syntax_spacer_size() {
        let html = r#"<spacer size="20"></spacer>"#;
        let diags = run(check_v1_syntax, html);
        assert!(diags
            .iter()
            .any(|d| d.rule == "v1-syntax" && d.message.contains("size")));
    }

    #[test]
    fn v1_spacer_sizes_for_one_screen_are_reported() {
        for (old, new) in [("size-sm", "sm"), ("size-lg", "lg")] {
            let html = format!(r#"<spacer {old}="20"></spacer>"#);
            let diags = run(check_v1_syntax, &html);
            assert_eq!(diags.len(), 1, "{old}: {diags:?}");
            assert!(diags[0].message.contains(old), "{}", diags[0].message);
            let fix = diags[0].fix.as_deref().unwrap_or_default();
            assert!(fix.contains(&format!(r#"{new}="...""#)), "{fix}");
        }
    }

    #[test]
    fn every_name_that_migrate_renames_is_reported() {
        use crate::migrate::{V1_ATTRS, V1_TAGS};

        for (old, _) in V1_TAGS {
            let diags = run(check_v1_syntax, &format!("<{old}></{old}>"));
            assert_eq!(diags.len(), 1, "<{old}>: {diags:?}");
        }
        for (tag, old, _) in V1_ATTRS {
            let diags = run(check_v1_syntax, &format!(r#"<{tag} {old}="1"></{tag}>"#));
            assert_eq!(diags.len(), 1, "<{tag} {old}>: {diags:?}");
        }
    }

    #[test]
    fn a_v1_attribute_on_a_v1_tag_is_reported_with_the_tag() {
        let diags = run(check_v1_syntax, r#"<columns large="6"></columns>"#);
        let messages: Vec<&str> = diags.iter().map(|d| d.message.as_str()).collect();
        assert_eq!(diags.len(), 2, "{messages:?}");
        assert!(
            messages[0].starts_with("<columns> is v1 syntax"),
            "{messages:?}"
        );
        assert!(
            messages[1].starts_with(r#"<columns large="..."> is v1 syntax"#),
            "{messages:?}"
        );
    }

    #[test]
    fn test_v2_syntax_no_warnings() {
        let html = r#"<column sm="6" lg="8">content</column>"#;
        let diags = run(check_v1_syntax, html);
        assert!(diags.is_empty());
    }

    // --- Source-level checks ---

    #[test]
    fn test_missing_alt() {
        let html = r#"<container><img src="photo.jpg"></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "missing-alt"));
    }

    #[test]
    fn test_alt_present() {
        let html = r#"<container><img src="photo.jpg" alt="A photo"></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "missing-alt"));
    }

    #[test]
    fn test_button_no_href() {
        let html = r#"<container><button>Click</button></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "button-no-href"));
    }

    #[test]
    fn test_button_with_href() {
        let html = r#"<container><button href="http://example.com">Click</button></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "button-no-href"));
    }

    // --- <raw> blocks ---

    #[test]
    fn raw_block_button_is_not_a_component() {
        let html = r#"<container><raw><button type="submit">Plain</button></raw></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "button-no-href"));
    }

    #[test]
    fn raw_block_multiline_button_is_not_a_component() {
        let html = "<container>\n<raw>\n  <button type=\"submit\"\n    class=\"plain\">\n    Plain\n  </button>\n</raw>\n</container>";
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "button-no-href"));
    }

    #[test]
    fn raw_block_v1_syntax_is_ignored() {
        let html = "<container><raw><row><columns>As is</columns></row></raw></container>";
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "v1-syntax"));
    }

    #[test]
    fn raw_block_other_components_are_ignored() {
        let html = r#"<container><raw><video></video><hero></hero><social-link></social-link><button href="mailto:a@example.com">Mail</button></raw></container>"#;
        let diags = validate_source(html, &default_config());
        for rule in [
            "video-no-src",
            "hero-no-background",
            "social-link-no-platform",
            "mailto-in-button",
        ] {
            assert!(!diags.iter().any(|d| d.rule == rule), "{rule} reported");
        }
    }

    #[test]
    fn container_only_inside_raw_does_not_count() {
        let html = "<raw><container>As is</container></raw>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "missing-container"));
    }

    #[test]
    fn button_outside_raw_is_still_checked() {
        let html = r#"<container><raw><button href="/x">Plain</button></raw><button>Click</button></container>"#;
        let diags = validate_source(html, &default_config());
        let found: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "button-no-href")
            .collect();
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("Button #1"));
        assert!(found[0].message.contains("Click"));
    }

    #[test]
    fn raw_block_html_checks_still_apply() {
        // Raw content reaches the email as written, so checks on plain
        // HTML still cover it.
        let html = r#"<container><raw><img src="a.png"></raw></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "missing-alt"));
    }

    #[test]
    fn a_page_without_a_language_is_reported_where_it_starts() {
        let html = "<!doctype html>\n<html>\n<body><container>Hi</container></body></html>";
        let diags = validate_source(html, &default_config());
        let found = diags
            .iter()
            .find(|d| d.rule == "missing-lang")
            .expect("no finding");
        assert_eq!((found.line, found.column), (Some(2), Some(1)));
    }

    #[test]
    fn an_empty_language_is_no_language() {
        let html = r#"<html lang=""><body><container>Hi</container></body></html>"#;
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "missing-lang"));
    }

    #[test]
    fn a_page_with_a_language_is_fine() {
        let html = r#"<html lang="en"><body><container>Hi</container></body></html>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "missing-lang"));
    }

    #[test]
    fn a_template_without_a_page_has_no_language_to_set() {
        // The `<html>` tag is in a layout, or the content goes into the
        // page of another system.
        let html = "<container>Hi</container>";
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "missing-lang"));
    }

    #[test]
    fn the_language_of_a_layout_counts() {
        let config = default_config();
        let with = r#"<html lang="de"><body><container>Hi</container></body></html>"#;
        let diags = validate_source_assembled(
            "<container>Hi</container>",
            with,
            &config,
            &ValidateOptions::default(),
        );
        assert!(!diags.iter().any(|d| d.rule == "missing-lang"));

        let without = "<html><body><container>Hi</container></body></html>";
        let diags = validate_source_assembled(
            "<container>Hi</container>",
            without,
            &config,
            &ValidateOptions::default(),
        );
        let found = diags
            .iter()
            .find(|d| d.rule == "missing-lang")
            .expect("no finding");
        // The tag is in the layout, so the finding has no place in the
        // template.
        assert_eq!(found.line, None);
    }

    #[test]
    fn test_missing_container() {
        let html = "<row><columns>Hello</columns></row>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "missing-container"));
    }

    #[test]
    fn test_has_container() {
        let html = "<container><row><columns>Hello</columns></row></container>";
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "missing-container"));
    }

    #[test]
    fn test_missing_preheader() {
        let html = "<container><row><columns>Hello</columns></row></container>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "missing-preheader"));
    }

    #[test]
    fn test_has_preheader() {
        let html = r#"<span class="preheader">Preview text</span><container></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "missing-preheader"));
    }

    #[test]
    fn test_img_no_width() {
        let html = r#"<img src="photo.jpg" alt="test">"#;
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "img-no-width"));
    }

    #[test]
    fn test_video_no_src() {
        let html = r#"<container><video poster="poster.jpg"></video></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "video-no-src"));
    }

    #[test]
    fn test_video_with_src() {
        let html = r#"<container><video src="movie.mp4" poster="poster.jpg"></video></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "video-no-src"));
    }

    #[test]
    fn test_hero_no_background() {
        let html = "<container><hero><p>Content</p></hero></container>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "hero-no-background"));
    }

    #[test]
    fn test_hero_with_background() {
        let html = r#"<container><hero background="bg.jpg"><p>Content</p></hero></container>"#;
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "hero-no-background"));
    }

    #[test]
    fn test_social_link_no_platform() {
        let html = "<container><social-link href=\"#\">Link</social-link></container>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "social-link-no-platform"));
    }

    #[test]
    fn test_social_link_with_platform() {
        let html =
            "<container><social-link platform=\"facebook\" href=\"#\">FB</social-link></container>";
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "social-link-no-platform"));
    }

    #[test]
    fn test_generic_link_text() {
        let html = "<container><a href=\"https://example.com\">Click Here</a></container>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "generic-link-text"));
    }

    #[test]
    fn test_generic_link_text_learn_more() {
        let html = "<container><a href=\"https://example.com\">Learn More</a></container>";
        let diags = validate_source(html, &default_config());
        assert!(diags.iter().any(|d| d.rule == "generic-link-text"));
    }

    #[test]
    fn test_descriptive_link_text() {
        let html =
            "<container><a href=\"https://example.com\">View your order details</a></container>";
        let diags = validate_source(html, &default_config());
        assert!(!diags.iter().any(|d| d.rule == "generic-link-text"));
    }

    #[test]
    fn test_insecure_link() {
        let html = r#"<a href="http://example.com">Link</a>"#;
        let diags = run(check_insecure_link, html);
        assert!(diags.iter().any(|d| d.rule == "insecure-link"));
    }

    #[test]
    fn test_secure_link_ok() {
        let html = r#"<a href="https://example.com">Link</a>"#;
        let diags = run(check_insecure_link, html);
        assert!(!diags.iter().any(|d| d.rule == "insecure-link"));
    }

    #[test]
    fn test_insecure_link_localhost_excluded() {
        let html = r#"<a href="http://localhost:3000">Dev</a>"#;
        let diags = run(check_insecure_link, html);
        assert!(!diags.iter().any(|d| d.rule == "insecure-link"));
    }

    #[test]
    fn test_insecure_link_127_excluded() {
        let html = r#"<a href="http://127.0.0.1:8080">Dev</a>"#;
        let diags = run(check_insecure_link, html);
        assert!(!diags.iter().any(|d| d.rule == "insecure-link"));
    }

    #[test]
    fn test_empty_link_hash() {
        let html = r##"<a href="#">Link</a>"##;
        let diags = run(check_empty_link, html);
        assert!(diags.iter().any(|d| d.rule == "empty-link"));
    }

    #[test]
    fn test_empty_link_empty_string() {
        let html = r#"<a href="">Link</a>"#;
        let diags = run(check_empty_link, html);
        assert!(diags.iter().any(|d| d.rule == "empty-link"));
    }

    #[test]
    fn test_normal_link_ok() {
        let html = r#"<a href="https://example.com">Link</a>"#;
        let diags = run(check_empty_link, html);
        assert!(!diags.iter().any(|d| d.rule == "empty-link"));
    }

    #[test]
    fn test_bad_shortlink_youtube() {
        let html = r#"<a href="https://youtu.be/abc123">Video</a>"#;
        let diags = run(check_bad_shortlink, html);
        assert!(diags.iter().any(|d| d.rule == "bad-shortlink"));
    }

    #[test]
    fn test_bad_shortlink_bitly() {
        let html = r#"<a href="https://bit.ly/abc123">Link</a>"#;
        let diags = run(check_bad_shortlink, html);
        assert!(diags.iter().any(|d| d.rule == "bad-shortlink"));
    }

    #[test]
    fn test_normal_link_not_short() {
        let html = r#"<a href="https://www.youtube.com/watch?v=abc123">Video</a>"#;
        let diags = run(check_bad_shortlink, html);
        assert!(!diags.iter().any(|d| d.rule == "bad-shortlink"));
    }

    #[test]
    fn test_mailto_in_button() {
        let html =
            r#"<container><button href="mailto:test@example.com">Email Us</button></container>"#;
        let diags = run(check_mailto_in_button, html);
        assert!(diags.iter().any(|d| d.rule == "mailto-in-button"));
    }

    #[test]
    fn test_button_normal_href_no_mailto() {
        let html = r#"<container><button href="https://example.com">Click</button></container>"#;
        let diags = run(check_mailto_in_button, html);
        assert!(!diags.iter().any(|d| d.rule == "mailto-in-button"));
    }

    #[test]
    fn test_generic_alt_image() {
        let html = r#"<img src="photo.jpg" alt="image">"#;
        let diags = run(check_generic_alt, html);
        assert!(diags.iter().any(|d| d.rule == "generic-alt"));
    }

    #[test]
    fn test_generic_alt_logo() {
        let html = r#"<img src="logo.png" alt="Logo">"#;
        let diags = run(check_generic_alt, html);
        assert!(diags.iter().any(|d| d.rule == "generic-alt"));
    }

    #[test]
    fn test_generic_alt_single_char() {
        let html = r#"<img src="photo.jpg" alt="x">"#;
        let diags = run(check_generic_alt, html);
        assert!(diags.iter().any(|d| d.rule == "generic-alt"));
    }

    #[test]
    fn test_descriptive_alt_ok() {
        let html = r#"<img src="photo.jpg" alt="A golden retriever playing in the park">"#;
        let diags = run(check_generic_alt, html);
        assert!(!diags.iter().any(|d| d.rule == "generic-alt"));
    }

    #[test]
    fn test_img_with_width() {
        let html = r#"<img src="photo.jpg" width="600" alt="test">"#;
        let diags = validate_output(html);
        assert!(!diags.iter().any(|d| d.rule == "img-no-width"));
    }

    #[test]
    fn button_snippet_multibyte_no_panic() {
        let html = format!("<button>{}</button>", "ü".repeat(45));
        let diags = run(check_button_no_href, &html);
        assert_eq!(diags.len(), 1);
    }
}
