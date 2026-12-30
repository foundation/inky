//! With the components-only stylesheet, the rules for bare tags (`table`,
//! `td`, `img`) are for the markup that Inky writes. A table or an image
//! that the author wrote keeps the look of the email around it.
#![cfg(feature = "pipeline")]

use inky_core::pipeline::{FrameworkCss, Pipeline, PipelineOptions};
use inky_core::Config;

fn build(html: &str, options: PipelineOptions) -> String {
    Pipeline::new(Config::default(), options)
        .process(html, None, None)
        .expect("build")
        .html
}

fn components() -> PipelineOptions {
    PipelineOptions {
        fragment: true,
        framework_css: FrameworkCss::Components,
        ..PipelineOptions::default()
    }
}

/// The opening tag that holds `marker`.
fn tag<'a>(html: &'a str, marker: &str) -> &'a str {
    let at = html
        .find(marker)
        .unwrap_or_else(|| panic!("no {marker} in {html}"));
    let start = html[..at].rfind('<').unwrap();
    let end = at + html[at..].find('>').unwrap();
    &html[start..=end]
}

const RECEIPT: &str = r#"<callout>Note</callout>
<table class="details"><tr id="line"><td id="label">Total</td><td id="amount">$44.60</td></tr></table>
<p><img src="a.png" width="20" alt=""> text</p>"#;

#[test]
fn a_table_and_an_image_of_the_author_get_no_styles_of_the_components() {
    let html = build(RECEIPT, components());
    assert_eq!(
        tag(&html, r#"class="details""#),
        r#"<table class="details">"#
    );
    assert_eq!(tag(&html, r#"id="line""#), r#"<tr id="line">"#);
    assert_eq!(tag(&html, r#"id="label""#), r#"<td id="label">"#);
    assert_eq!(tag(&html, r#"id="amount""#), r#"<td id="amount">"#);
    assert_eq!(
        tag(&html, r#"src="a.png""#),
        r#"<img src="a.png" width="20" alt="">"#
    );
}

#[test]
fn the_markup_of_a_component_keeps_its_styles() {
    let html = build(RECEIPT, components());
    let table = tag(&html, r#"class="callout""#);
    assert!(table.contains("border-collapse:collapse"), "{table}");
    let inner = tag(&html, r#"class="callout-inner""#);
    assert!(inner.contains("padding-top:10px"), "{inner}");
    assert!(inner.contains("vertical-align:top"), "{inner}");
    assert!(inner.contains("border:1px solid"), "{inner}");
}

#[test]
fn the_output_has_no_mark_of_whose_markup_it_is() {
    let source = format!(
        r#"{RECEIPT}<button href="https://example.com">Go</button><row><column><menu><item href="/">a</item></menu></column></row>"#
    );
    for inline_css in [true, false] {
        let html = build(
            &source,
            PipelineOptions {
                inline_css,
                ..components()
            },
        );
        assert!(!html.contains("data-inky-own"), "{html}");
    }
}

#[test]
fn a_table_of_the_author_inside_a_component_gets_no_styles_either() {
    let source = r#"<row><column><callout><table id="own"><tr><td id="cell">x</td></tr></table><img id="pic" src="a.png"></callout></column></row>"#;
    let html = build(source, components());
    assert_eq!(tag(&html, r#"id="own""#), r#"<table id="own">"#);
    assert_eq!(tag(&html, r#"id="cell""#), r#"<td id="cell">"#);
    assert_eq!(tag(&html, r#"id="pic""#), r#"<img id="pic" src="a.png">"#);
    // The column around it is Inky's own.
    assert!(tag(&html, "small-12").contains("padding"), "{html}");
}

#[test]
fn a_table_inside_raw_is_the_author_s_too() {
    let html = build(
        r#"<callout>x</callout><raw><table id="own"><tr><td>x</td></tr></table></raw>"#,
        components(),
    );
    assert_eq!(tag(&html, r#"id="own""#), r#"<table id="own">"#);
}

#[test]
fn the_author_s_own_css_and_style_still_reach_the_author_s_table() {
    let source = r#"<style>table.details td{padding:10px 0}</style>
<style type="text/scss">td { color: #123456; }</style>
<callout>Note</callout>
<table class="details"><tr><td id="amount" style="text-align:right">$44.60</td></tr></table>"#;
    let html = build(source, components());
    let cell = tag(&html, r#"id="amount""#);
    assert!(cell.contains("padding:10px 0"), "{cell}");
    assert!(cell.contains("color:#123456"), "{cell}");
    assert!(cell.contains("text-align:right"), "{cell}");
    assert!(!cell.contains("vertical-align"), "{cell}");
    assert!(!cell.contains("word-wrap"), "{cell}");
}

#[test]
fn a_class_of_the_framework_on_the_author_s_table_still_works() {
    let html = build(
        r#"<callout>x</callout><table><tr><td id="cell" class="text-right">x</td></tr></table>"#,
        components(),
    );
    assert!(
        tag(&html, r#"id="cell""#).contains("text-align:right"),
        "{html}"
    );
}

#[test]
fn the_whole_stylesheet_still_styles_every_table() {
    let html = build(
        RECEIPT,
        PipelineOptions {
            framework_css: FrameworkCss::Full,
            ..components()
        },
    );
    assert!(
        tag(&html, r#"class="details""#).contains("border-collapse:collapse"),
        "{html}"
    );
    assert!(tag(&html, r#"id="amount""#).contains("padding:0"), "{html}");
}

#[test]
fn a_whole_email_with_the_components_stylesheet_leaves_the_author_s_table_alone_too() {
    let html = build(
        &format!("<html><head></head><body><container>{RECEIPT}</container></body></html>"),
        PipelineOptions {
            fragment: false,
            ..components()
        },
    );
    assert_eq!(
        tag(&html, r#"class="details""#),
        r#"<table class="details">"#
    );
    assert!(
        tag(&html, r#"class="container""#).contains("border-collapse"),
        "{html}"
    );
}
