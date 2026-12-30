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
