//! Which components a template uses: a tool shows it to the author, and it
//! is how a plain HTML tag that Inky took over gets noticed.

use inky_core::catalog::{self, ComponentUse};
use inky_core::Config;

fn usage(html: &str) -> Vec<(String, usize, bool)> {
    catalog::usage(html, &Config::default())
        .into_iter()
        .map(
            |ComponentUse {
                 tag,
                 count,
                 html_element,
             }| (tag, count, html_element),
        )
        .collect()
}

#[test]
fn components_are_counted_in_the_order_they_first_appear() {
    let html = r#"<container><row><column>A</column><column>B</column></row></container>
<button href="https://example.com">Go</button>"#;
    assert_eq!(
        usage(html),
        [
            ("container".to_string(), 1, false),
            ("row".to_string(), 1, false),
            ("column".to_string(), 2, false),
            ("button".to_string(), 1, true),
        ]
    );
}

#[test]
fn another_name_counts_for_its_component() {
    let html =
        "<row><columns>A</columns><column>B</column></row><h-line></h-line><preview>Hi</preview>";
    assert_eq!(
        usage(html),
        [
            ("row".to_string(), 1, false),
            ("column".to_string(), 2, false),
            ("divider".to_string(), 1, false),
            ("preheader".to_string(), 1, false),
        ]
    );
}

#[test]
fn plain_html_and_raw_content_are_not_counted() {
    let html =
        "<p>Text</p><raw><blockquote>Plain</blockquote></raw><blockquote>Styled</blockquote>";
    assert_eq!(usage(html), [("blockquote".to_string(), 1, true)]);
}

#[test]
fn a_template_without_components_uses_none() {
    assert!(usage("<p>Just text</p>").is_empty());
}
