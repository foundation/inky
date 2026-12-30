//! The CSS that inlining leaves in a `<style>` block: a build can hand it
//! over apart from the HTML, and can leave out the rules for classes the
//! email does not use.
#![cfg(feature = "pipeline")]

use inky_core::pipeline::{FrameworkCss, Pipeline, PipelineOptions, Processed};
use inky_core::Config;

fn build(html: &str, options: PipelineOptions) -> Processed {
    Pipeline::new(Config::default(), options)
        .process(html, None, None)
        .expect("build")
}

fn fragment() -> PipelineOptions {
    PipelineOptions {
        fragment: true,
        framework_css: FrameworkCss::Components,
        ..PipelineOptions::default()
    }
}

const BADGE: &str = r##"<p>Hello <badge color="#136933">ok</badge></p>"##;

// --- the CSS apart from the HTML ---

#[test]
fn a_build_keeps_its_style_block_unless_asked() {
    let built = build(BADGE, fragment());
    assert!(built.html.contains("<style"), "{}", built.html);
    assert_eq!(built.css, None);
}

#[test]
fn separate_css_takes_the_style_block_out_of_a_fragment() {
    let together = build(BADGE, fragment());
    let apart = build(
        BADGE,
        PipelineOptions {
            separate_css: true,
            ..fragment()
        },
    );
    assert!(!apart.html.contains("<style"), "{}", apart.html);
    assert!(apart.html.contains(">ok</span>"), "{}", apart.html);
    let css = apart.css.expect("css");
    assert!(css.contains("@media"), "{css}");
    assert!(
        !css.contains("<style") && !css.contains("</style>"),
        "{css}"
    );
    // Nothing is lost: the HTML and the CSS are what the one result held.
    assert!(together.html.starts_with(apart.html.trim_end()));
    assert!(together.html.contains(css.lines().next().unwrap()));
}

#[test]
fn separate_css_gives_an_empty_text_when_no_css_is_left() {
    let built = build(
        BADGE,
        PipelineOptions {
            separate_css: true,
            framework_css: FrameworkCss::None,
            ..fragment()
        },
    );
    assert_eq!(built.css.as_deref(), Some(""));
}

#[test]
fn separate_css_takes_the_whole_stylesheet_when_nothing_is_inlined() {
    let built = build(
        BADGE,
        PipelineOptions {
            separate_css: true,
            inline_css: false,
            ..fragment()
        },
    );
    assert!(!built.html.contains("<style"), "{}", built.html);
    assert!(built.css.unwrap().contains(".badge{"));
}

#[test]
fn separate_css_works_for_a_whole_email() {
    let built = build(
        "<html><head></head><body><container><p>x</p></container></body></html>",
        PipelineOptions {
            separate_css: true,
            ..PipelineOptions::default()
        },
    );
    assert!(!built.html.contains("<style"), "{}", built.html);
    assert!(built.html.contains("<body"), "{}", built.html);
    assert!(built.css.unwrap().contains("@media"));
}

#[test]
fn a_style_block_for_one_client_stays_in_the_html() {
    let html = "<p>x</p><!--[if mso]><style>p{margin:0}</style><![endif]-->";
    let built = build(
        html,
        PipelineOptions {
            separate_css: true,
            inline_css: false,
            framework_css: FrameworkCss::None,
            ..fragment()
        },
    );
    assert!(
        built
            .html
            .contains("<!--[if mso]><style>p{margin:0}</style><![endif]-->"),
        "{}",
        built.html
    );
    assert_eq!(built.css.as_deref(), Some(""));
}

#[test]
fn a_style_block_for_one_medium_keeps_its_medium() {
    let html = r#"<p>x</p><style media="print">p{color:#000}</style><style>p{margin:0}</style>"#;
    let built = build(
        html,
        PipelineOptions {
            separate_css: true,
            inline_css: false,
            framework_css: FrameworkCss::None,
            ..fragment()
        },
    );
    assert!(!built.html.contains("<style"), "{}", built.html);
    assert_eq!(
        built.css.as_deref(),
        Some("@media print{p{color:#000}}\np{margin:0}")
    );
}

// --- only the rules for the classes in use ---

fn leftover(html: &str, trim_css: bool) -> String {
    build(
        html,
        PipelineOptions {
            separate_css: true,
            trim_css,
            ..fragment()
        },
    )
    .css
    .unwrap()
}

#[test]
fn trim_css_leaves_out_the_rules_for_classes_that_are_not_used() {
    let whole = leftover(BADGE, false);
    let trimmed = leftover(BADGE, true);
    assert!(whole.contains("small-6") && whole.contains("callout"));
    assert!(!trimmed.contains("small-"), "{trimmed}");
    assert!(!trimmed.contains("callout"), "{trimmed}");
    // A badge has no rule that cannot be inlined.
    assert_eq!(trimmed, "");
    assert!(
        trimmed.len() * 4 < whole.len(),
        "{} of {}",
        trimmed.len(),
        whole.len()
    );
}

#[test]
fn trim_css_keeps_the_rules_for_the_classes_in_use() {
    let html =
        r#"<row><column small="6" large="4"><callout class="primary">x</callout></column></row>"#;
    let trimmed = leftover(html, true);
    assert!(trimmed.contains("small-6"), "{trimmed}");
    assert!(!trimmed.contains("small-5"), "{trimmed}");
    assert!(!trimmed.contains("small-offset"), "{trimmed}");
    // The dark look of the callout stays, and of nothing else.
    assert!(trimmed.contains("th.callout-inner.primary"), "{trimmed}");
    assert!(!trimmed.contains("callout-inner.secondary"), "{trimmed}");
    assert!(!trimmed.contains("alert-inner"), "{trimmed}");
}

#[test]
fn trim_css_gives_the_used_elements_the_same_inline_styles() {
    let html =
        r#"<row><column small="6" large="4"><callout class="primary">x</callout></column></row>"#;
    let whole = build(
        html,
        PipelineOptions {
            separate_css: true,
            ..fragment()
        },
    );
    let trimmed = build(
        html,
        PipelineOptions {
            separate_css: true,
            trim_css: true,
            ..fragment()
        },
    );
    assert_eq!(whole.html, trimmed.html);
}

#[test]
fn trim_css_keeps_a_class_that_the_author_writes() {
    let html = r#"<style>.note{color:#333}.unused{color:red}@media (max-width:596px){.note{color:#000}.unused{color:#111}}</style><p class="note">x</p>"#;
    let trimmed = build(
        html,
        PipelineOptions {
            trim_css: true,
            inline_css: false,
            ..fragment()
        },
    )
    .html;
    assert!(trimmed.contains(".note{color:#333}"), "{trimmed}");
    // A style block of the author is not the framework's: it is left alone.
    assert!(trimmed.contains(".unused{color:red}"), "{trimmed}");
}

// --- where the style block goes ---

const PAGE: &str = r#"<!doctype html><html><head><title>t</title><style>p{color:red} @media (max-width:600px){ .x{padding:0!important} }</style></head><body><p class="x">hi</p><row><columns small="12" large="6">a</columns><columns small="12" large="6">b</columns></row></body></html>"#;

/// The head of an email, and what comes after it.
fn head_and_body(html: &str) -> (&str, &str) {
    html.split_at(html.find("</head>").expect("the email has a head"))
}

// Gmail reads a `<style>` block in the `<head>` and not one in the `<body>`.
#[test]
fn a_whole_email_keeps_its_leftover_css_in_the_head() {
    for framework_css in [
        FrameworkCss::Full,
        FrameworkCss::Components,
        FrameworkCss::None,
    ] {
        let built = build(
            PAGE,
            PipelineOptions {
                framework_css,
                ..PipelineOptions::default()
            },
        );
        let (head, body) = head_and_body(&built.html);
        assert!(
            head.contains("@media (max-width:600px)"),
            "{framework_css:?}: {}",
            built.html
        );
        assert!(
            !body.contains("<style"),
            "{framework_css:?}: {}",
            built.html
        );
    }
}

#[test]
fn the_rules_that_stack_the_columns_are_in_the_head() {
    let built = build(
        PAGE,
        PipelineOptions {
            framework_css: FrameworkCss::Components,
            trim_css: true,
            ..PipelineOptions::default()
        },
    );
    let (head, _) = head_and_body(&built.html);
    assert!(head.contains("th.small-12"), "{}", built.html);
}

#[test]
fn a_style_block_for_one_client_stays_in_the_head_with_its_comment() {
    let built = build(
        "<html><head><!--[if mso]><style>.x{font-family:Arial !important}</style><![endif]--></head><body><p>Hello</p></body></html>",
        PipelineOptions::default(),
    );
    let (head, _) = head_and_body(&built.html);
    assert!(
        head.contains("<!--[if mso]><style>.x{font-family:Arial !important}</style><![endif]-->"),
        "{}",
        built.html
    );
}

// A browser looks for the charset in the first 1024 bytes of a page, and
// the leftover CSS of the full stylesheet is longer than that.
#[test]
fn the_leftover_css_comes_after_the_other_tags_of_the_head() {
    let built = build(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>Grüße</title><!--[if mso]><style>.m{font-family:Arial !important}</style><![endif]--><style>@media (max-width:600px){ .x{padding:0!important} }</style></head><body><container><p class="x">hi</p></container></body></html>"#,
        PipelineOptions::default(),
    );
    let (head, _) = head_and_body(&built.html);
    let charset = head.find("<meta charset").expect("charset");
    let title = head.find("<title>").expect("title");
    let style = head
        .find("@media (max-width:600px)")
        .expect("the leftover CSS");
    assert!(charset < 1024, "{charset}");
    assert!(charset < style && title < style, "{head}");
    // The block for one client stays where it was, inside its comment.
    assert!(
        head.contains("<!--[if mso]><style>.m{font-family:Arial !important}</style><![endif]-->"),
        "{head}"
    );
    assert!(head.trim_end().ends_with("</style>"), "{head}");
}

// A fragment has no head: its style block comes after its markup.
#[test]
fn a_fragment_has_its_leftover_css_after_its_markup() {
    let built = build(
        r#"<row><columns small="12" large="6">a</columns><columns small="12" large="6">b</columns></row>"#,
        fragment(),
    );
    let style = built.html.find("<style").expect("a style block");
    assert!(
        built.html.rfind("</table>").unwrap() < style,
        "{}",
        built.html
    );
    assert!(!built.html.contains("<head"), "{}", built.html);
}
