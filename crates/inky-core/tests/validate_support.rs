//! `unsupported-css` and `unsupported-html`: CSS and HTML that the author
//! wrote and that major email clients do not support. A finding says where
//! it is and which clients fail, from caniemail's data.

use inky_core::validate::{self, Diagnostic, ValidateOptions};
use inky_core::Config;

fn run(html: &str) -> Vec<Diagnostic> {
    validate::validate_source_with(html, &Config::default(), &ValidateOptions::default())
}

fn css(html: &str) -> Vec<Diagnostic> {
    run(html)
        .into_iter()
        .filter(|d| d.rule == "unsupported-css")
        .collect()
}

fn markup(html: &str) -> Vec<Diagnostic> {
    run(html)
        .into_iter()
        .filter(|d| d.rule == "unsupported-html")
        .collect()
}

fn one(found: &[Diagnostic]) -> &Diagnostic {
    assert_eq!(found.len(), 1, "{found:#?}");
    &found[0]
}

// --- CSS in a style attribute ---

#[test]
fn flex_in_a_style_attribute_names_the_client_that_fails() {
    let found = css(r#"<div style="display: flex">Hi</div>"#);
    let d = one(&found);
    assert!(d.message.contains("display: flex"), "{}", d.message);
    assert!(d.message.contains("Outlook (Windows)"), "{}", d.message);
}

#[test]
fn the_finding_says_where_the_tag_is() {
    let found = css("<p>Hi</p>\n  <div style=\"display:grid\">Hi</div>");
    let d = one(&found);
    assert_eq!((d.line, d.column), (Some(2), Some(3)));
    assert_eq!(d.element.as_deref(), Some("<div style=\"display:grid\">"));
}

#[test]
fn each_feature_of_one_style_attribute_is_a_finding() {
    let found = css(r#"<div style="display: flex; gap: 8px; justify-content: center">Hi</div>"#);
    assert_eq!(found.len(), 3, "{found:#?}");
}

#[test]
fn a_property_is_matched_by_its_whole_name() {
    // `gap` is not `grid-gap-thing`, and `float` is not `--float`.
    let found = css(
        r#"<td style="text-transform: uppercase; font-size-adjust: none; border-collapse: collapse">Hi</td>"#,
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_value_is_matched_and_not_the_property_alone() {
    let fine = css(r#"<td style="display: block; position: static; float: none">Hi</td>"#);
    assert!(fine.is_empty(), "{fine:#?}");
    let found = css(r#"<td style="position: absolute">Hi</td>"#);
    assert!(one(&found).message.contains("Gmail"), "{found:#?}");
}

#[test]
fn css_that_email_clients_support_is_fine() {
    let found = css(concat!(
        r#"<td style="color: #333; background: #fff url('a.png') no-repeat; padding: 10px 20px; "#,
        r#"font: bold 16px/1.4 Helvetica, Arial, sans-serif; border-radius: 4px; "#,
        r#"color: rgb(10, 20, 30); background-color: rgba(0, 0, 0, 0.5); max-width: 100%">Hi</td>"#,
    ));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_css_variable_is_reported_where_it_is_set_and_where_it_is_used() {
    let set = css(r#"<td style="--brand: #f00">Hi</td>"#);
    assert!(one(&set).message.contains("Gmail"), "{set:#?}");
    let used = css(r#"<td style="color: var(--brand)">Hi</td>"#);
    assert_eq!(used.len(), 1, "{used:#?}");
}

#[test]
fn a_function_is_matched_by_its_whole_name() {
    assert_eq!(
        css(r#"<td style="width: calc(100% - 20px)">Hi</td>"#).len(),
        1
    );
    assert_eq!(
        css(r#"<td style="width: min(100%, 600px)">Hi</td>"#).len(),
        1
    );
    assert_eq!(
        css(r#"<td style="font-size: clamp(14px, 2vw, 18px)">Hi</td>"#).len(),
        1
    );
    // `minmax(` is neither `min(` nor `max(`, and a URL is not a function.
    let fine = css(r#"<td style="background-image: url('calc(1).png')">Hi</td>"#);
    assert!(fine.is_empty(), "{fine:#?}");
}

#[test]
fn rgb_with_spaces_is_reported_and_says_what_gmail_does() {
    let found = css(r#"<td style="color: rgb(10 20 30 / 50%)">Hi</td>"#);
    let d = one(&found);
    assert!(d.message.contains("Gmail"), "{}", d.message);
    let fix = d.fix.as_deref().unwrap_or("");
    assert!(fix.contains("commas"), "{fix}");
}

#[test]
fn a_modern_color_function_is_reported() {
    let found = css(r#"<td style="color: oklch(60% 0.2 20)">Hi</td>"#);
    assert!(one(&found).message.contains("oklch"), "{found:#?}");
}

#[test]
fn rem_is_reported_and_em_is_not() {
    assert_eq!(css(r#"<td style="font-size: 1.5rem">Hi</td>"#).len(), 1);
    assert!(css(r#"<td style="font-size: 1.5em; margin: 0 auto">Hi</td>"#).is_empty());
}

#[test]
fn a_logical_property_is_reported() {
    let found = css(r#"<td style="margin-inline-start: 8px">Hi</td>"#);
    assert!(
        one(&found).message.contains("margin-inline-start"),
        "{found:#?}"
    );
}

#[test]
fn a_style_on_a_component_is_checked_too() {
    let found = css(r#"<column style="display: flex">Hi</column>"#);
    assert_eq!(found.len(), 1, "{found:#?}");
}

#[test]
fn a_style_with_a_merge_tag_is_read_as_far_as_it_goes() {
    let found = css(r#"<td style="color: {{ color }}; display: flex">Hi</td>"#);
    assert_eq!(found.len(), 1, "{found:#?}");
}

// --- Content that Outlook for Windows does not get ---

#[test]
fn inside_not_outlook_a_feature_that_only_outlook_for_windows_fails_is_fine() {
    let found = css(r#"<not-outlook><div style="display: flex">Hi</div></not-outlook>"#);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn inside_not_outlook_the_other_clients_are_still_named() {
    let found = css(r#"<not-outlook><div style="justify-content: center">Hi</div></not-outlook>"#);
    let d = one(&found);
    assert!(d.message.contains("Gmail"), "{}", d.message);
    assert!(!d.message.contains("Windows"), "{}", d.message);
}

#[test]
fn a_conditional_comment_for_not_outlook_counts_as_not_outlook() {
    let found = css(
        "<!--[if !mso]><!-->\n<div style=\"display: flex\">Hi</div>\n<!--<![endif]-->\n<div style=\"display: grid\">Hi</div>",
    );
    let d = one(&found);
    assert!(d.message.contains("display: grid"), "{}", d.message);
}

// --- CSS in a style block ---

#[test]
fn a_declaration_in_a_style_block_is_reported_at_its_own_line() {
    let html = "<style>\n  .a { color: red; }\n  .b {\n    display: flex;\n  }\n</style>";
    let found = css(html);
    let d = one(&found);
    assert_eq!((d.line, d.column), (Some(4), Some(5)));
    assert_eq!(d.element.as_deref(), Some("display: flex"));
}

#[test]
fn a_feature_used_more_than_once_in_a_style_block_is_one_finding_with_a_count() {
    let html = "<style>.a { display: flex } .b { display: flex } .c { display:flex }</style>";
    let found = css(html);
    let d = one(&found);
    assert!(d.message.contains("2 more"), "{}", d.message);
}

#[test]
fn a_media_query_is_content_that_outlook_for_windows_does_not_get() {
    let html =
        "<style>@media (max-width: 600px) { .a { display: flex; align-items: center } }</style>";
    let found = css(html);
    let d = one(&found);
    assert!(d.message.contains("align-items"), "{}", d.message);
    assert!(!d.message.contains("Windows"), "{}", d.message);
}

#[test]
fn a_selector_and_a_comment_in_a_style_block_are_not_declarations() {
    let html = "<style>/* display: flex; */ a:hover { color: red } .gap { color: blue } @import url('a.css');</style>";
    assert!(css(html).is_empty(), "{:#?}", css(html));
}

#[test]
fn a_style_block_for_outlook_only_is_not_checked() {
    let html = "<!--[if mso]><style>.a { display: flex }</style><![endif]-->";
    assert!(css(html).is_empty(), "{:#?}", css(html));
}

#[test]
fn css_inside_raw_is_not_checked() {
    let html =
        r#"<raw><div style="display: flex">Hi</div><style>.a { display: grid }</style></raw>"#;
    assert!(css(html).is_empty(), "{:#?}", css(html));
}

// --- HTML ---

#[test]
fn an_element_that_clients_remove_is_reported() {
    for (html, name) in [
        (
            "<picture><img src=\"a.png\" alt=\"\"></picture>",
            "<picture>",
        ),
        ("<svg width=\"10\" height=\"10\"></svg>", "<svg>"),
        ("<audio src=\"a.mp3\"></audio>", "<audio>"),
        ("<form action=\"https://example.com\"></form>", "<form>"),
        ("<object data=\"a.pdf\"></object>", "<object>"),
    ] {
        let found = markup(html);
        let d = one(&found);
        assert!(d.message.contains(name), "{}", d.message);
        assert!(d.message.contains("Outlook"), "{}", d.message);
        assert_eq!((d.line, d.column), (Some(1), Some(1)));
    }
}

#[test]
fn a_webp_or_avif_image_is_reported_for_outlook_for_windows() {
    for html in [
        r#"<img src="https://example.com/a.webp" alt="A" width="10">"#,
        r#"<img src="a.AVIF?v=2" alt="A" width="10">"#,
        r#"<image src="a.webp" alt="A" width="10"></image>"#,
        r##"<hero background="a.webp" bg-color="#333">Hi</hero>"##,
    ] {
        let found = markup(html);
        let d = one(&found);
        assert!(
            d.message.contains("Outlook (Windows)"),
            "{html}: {}",
            d.message
        );
    }
}

#[test]
fn an_image_in_the_markup_as_base64_is_reported_for_gmail() {
    let found = markup(r#"<img src="data:image/png;base64,iVBORw0KGgo=" alt="A" width="10">"#);
    assert!(one(&found).message.contains("Gmail"), "{found:#?}");
}

#[test]
fn common_image_formats_are_fine() {
    let html = r#"<img src="a.png" alt="A" width="10"><img src="a.jpg?x=.webp" alt="B" width="10"><img src="{{ url }}" alt="C" width="10"><img src="a.gif" alt="D" width="10">"#;
    assert!(markup(html).is_empty(), "{:#?}", markup(html));
}

#[test]
fn inside_not_outlook_a_webp_image_is_fine() {
    let html = r#"<not-outlook><img src="a.webp" alt="A" width="10"></not-outlook>"#;
    assert!(markup(html).is_empty(), "{:#?}", markup(html));
}

#[test]
fn html_inside_raw_is_not_checked() {
    let html = r#"<raw><picture><img src="a.webp" alt=""></picture></raw>"#;
    assert!(markup(html).is_empty(), "{:#?}", markup(html));
}

// --- The rules ---

#[test]
fn both_rules_can_be_turned_off() {
    let options = ValidateOptions {
        disabled: vec![
            "unsupported-css".to_string(),
            "unsupported-html".to_string(),
        ],
        ..ValidateOptions::default()
    };
    assert!(options.check().is_ok());
    let found = validate::validate_source_with(
        r#"<picture><img src="a.png" alt="" style="display: flex"></picture>"#,
        &Config::default(),
        &options,
    );
    assert!(
        found.iter().all(|d| !d.rule.starts_with("unsupported-")),
        "{found:#?}"
    );
}

#[test]
fn the_old_outlook_rule_is_gone() {
    let options = ValidateOptions {
        disabled: vec!["outlook-unsupported-css".to_string()],
        ..ValidateOptions::default()
    };
    assert!(options.check().is_err());
    let found = validate::validate_with(
        r##"<button href="https://example.com" radius>Go</button><div style="display: flex">Hi</div>"##,
        &Config::default(),
        &ValidateOptions {
            fragment: true,
            ..ValidateOptions::default()
        },
    );
    assert!(
        found.iter().all(|d| d.rule != "outlook-unsupported-css"),
        "{found:#?}"
    );
    assert_eq!(
        found.iter().filter(|d| d.rule == "unsupported-css").count(),
        1,
        "{found:#?}"
    );
}
