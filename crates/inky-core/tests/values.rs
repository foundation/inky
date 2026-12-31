//! An attribute that takes one of a few words has the words in the catalog,
//! and the validator reports a word that is not one of them.
//!
//! The words are the ones of Yeti, the Foundation framework for sites: a
//! size is `xs`, `sm`, `md` or `lg`, and a color of the theme is `primary`,
//! `secondary`, `success`, `warning` or `alert`. The names Inky had before
//! (`small`, `info`) still work.

use inky_core::catalog::{self, AttributeInfo};
use inky_core::validate::{self, Diagnostic, ValidateOptions};
use inky_core::{Config, Inky};

const THEME_COLORS: [&str; 5] = ["primary", "secondary", "success", "warning", "alert"];

fn attribute(tag: &str, name: &str) -> AttributeInfo {
    catalog::components(&Config::default())
        .into_iter()
        .find(|c| c.tag == tag)
        .unwrap_or_else(|| panic!("no <{tag}> in the catalog"))
        .attributes
        .into_iter()
        .find(|a| a.name == name)
        .unwrap_or_else(|| panic!("<{tag}> has no attribute {name}"))
}

fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

fn findings(html: &str) -> Vec<Diagnostic> {
    validate::validate_source_with(html, &Config::default(), &ValidateOptions::default())
        .into_iter()
        .filter(|d| d.rule == "unknown-value")
        .collect()
}

fn fix(diagnostic: &Diagnostic) -> &str {
    diagnostic.fix.as_deref().unwrap_or("")
}

// --- The catalog ---

#[test]
fn the_catalog_lists_the_sizes_of_a_button() {
    let size = attribute("button", "size");
    assert_eq!(size.values, ["xs", "sm", "md", "lg"]);
    assert_eq!(size.default, Some("md"));
}

#[test]
fn a_color_of_the_theme_is_the_same_five_words_on_every_component() {
    for tag in ["button", "callout", "code-box"] {
        assert_eq!(attribute(tag, "color").values, THEME_COLORS, "<{tag}>");
    }
}

#[test]
fn the_type_of_an_alert_is_a_color_of_the_theme() {
    let kind = attribute("alert", "type");
    assert_eq!(kind.values, ["primary", "success", "warning", "alert"]);
    assert_eq!(kind.default, Some("primary"));
}

#[test]
fn an_attribute_that_takes_any_text_lists_no_values() {
    assert!(attribute("button", "href").values.is_empty());
    assert!(attribute("badge", "color").values.is_empty());
}

#[cfg(all(feature = "pipeline", feature = "serialize"))]
#[test]
fn the_values_are_in_the_json_of_the_catalog() {
    let json: serde_json::Value = serde_json::from_str(&inky_core::api::components()).unwrap();
    let button = json
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["tag"] == "button")
        .unwrap();
    let attribute = |name: &str| {
        button["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == name)
            .unwrap()
            .clone()
    };
    assert_eq!(
        attribute("size")["values"],
        serde_json::json!(["xs", "sm", "md", "lg"])
    );
    // An attribute without a list has no key, as it has no `default`.
    assert!(attribute("href").get("values").is_none());
    // The older names are not a part of the language an agent should write.
    assert!(!attribute("size").to_string().contains("small"));
}

// --- What the components write ---

#[test]
fn a_size_of_a_button_gives_the_class_of_the_stylesheet() {
    for (size, class) in [("xs", "tiny"), ("sm", "small"), ("lg", "large")] {
        let output = transform(&format!(r##"<button size="{size}" href="#">Go</button>"##));
        assert!(
            output.contains(&format!(r#"class="button {class}""#)),
            "size {size}: {output}"
        );
    }
}

#[test]
fn the_middle_size_of_a_button_is_the_button_without_a_size() {
    assert_eq!(
        transform(r##"<button size="md" href="#">Go</button>"##),
        transform(r##"<button href="#">Go</button>"##)
    );
}

#[test]
fn the_older_sizes_of_a_button_still_work() {
    for size in ["tiny", "small", "large"] {
        let output = transform(&format!(r##"<button size="{size}" href="#">Go</button>"##));
        assert!(
            output.contains(&format!(r#"class="button {size}""#)),
            "size {size}: {output}"
        );
    }
}

#[test]
fn a_small_code_box_is_sm() {
    assert_eq!(
        transform(r#"<code-box size="sm">A1B2</code-box>"#),
        transform(r#"<code-box size="small">A1B2</code-box>"#)
    );
    assert!(transform(r#"<code-box size="sm">A1B2</code-box>"#)
        .contains(r#"<td class="code-box-inner small""#));
}

#[test]
fn the_type_of_an_alert_gives_the_class_of_the_stylesheet() {
    for (kind, class) in [
        ("primary", "alert-info"),
        ("success", "alert-success"),
        ("warning", "alert-warning"),
        ("alert", "alert-error"),
    ] {
        let output = transform(&format!(r#"<alert type="{kind}">Hi</alert>"#));
        assert!(
            output.contains(&format!(r#"class="alert {class}""#)),
            "type {kind}: {output}"
        );
    }
}

#[test]
fn the_older_types_of_an_alert_still_work() {
    assert_eq!(
        transform(r#"<alert type="info">Hi</alert>"#),
        transform(r#"<alert type="primary">Hi</alert>"#)
    );
    assert_eq!(
        transform(r#"<alert type="error">Hi</alert>"#),
        transform(r#"<alert type="alert">Hi</alert>"#)
    );
    assert_eq!(
        transform("<alert>Hi</alert>"),
        transform(r#"<alert type="primary">Hi</alert>"#)
    );
}

// --- The validator ---

#[test]
fn a_value_that_is_not_in_the_list_is_reported() {
    let found = findings(r##"<button size="huge" href="#">Go</button>"##);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains(r#"<button size="huge">"#),
        "{}",
        found[0].message
    );
    for size in ["xs", "sm", "md", "lg"] {
        assert!(fix(&found[0]).contains(size), "{}", fix(&found[0]));
    }
}

#[test]
fn the_finding_says_where_the_tag_is() {
    let found = findings("<row>\n  <callout color=\"info\">Hi</callout>\n</row>");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].line, found[0].column), (Some(2), Some(3)));
    assert_eq!(
        found[0].element.as_deref(),
        Some("<callout color=\"info\">")
    );
}

#[test]
fn a_misspelled_value_is_answered_with_the_nearest_one() {
    let found = findings(r##"<button color="sucess" href="#">Go</button>"##);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        fix(&found[0]).contains(r#"Did you mean "success"?"#),
        "{}",
        fix(&found[0])
    );
}

#[test]
fn a_misspelled_older_name_is_answered_with_the_name_of_today() {
    let found = findings(r##"<button size="smal" href="#">Go</button>"##);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        fix(&found[0]).contains(r#"Did you mean "sm"?"#),
        "{}",
        fix(&found[0])
    );
}

#[test]
fn a_word_for_the_same_color_is_answered_with_the_color() {
    // `danger` and `error` are red in other frameworks, `info` is blue.
    for (word, color) in [("danger", "alert"), ("error", "alert"), ("info", "primary")] {
        let found = findings(&format!(r##"<button color="{word}" href="#">Go</button>"##));
        assert_eq!(found.len(), 1, "{word}: {found:?}");
        assert!(
            fix(&found[0]).contains(&format!(r#"Did you mean "{color}"?"#)),
            "{word}: {}",
            fix(&found[0])
        );
    }
}

#[test]
fn every_value_of_every_list_is_fine() {
    let html = concat!(
        r##"<button size="xs" color="primary" href="#">Go</button>"##,
        r##"<button size="sm" color="secondary" href="#">Go</button>"##,
        r##"<button size="md" color="success" href="#">Go</button>"##,
        r##"<button size="lg" color="warning" href="#">Go</button>"##,
        r##"<button color="alert" href="#">Go</button>"##,
        r#"<callout color="success">Hi</callout>"#,
        r#"<code-box size="sm" color="warning" align="left">A1</code-box>"#,
        r#"<alert type="primary">Hi</alert><alert type="alert">Hi</alert>"#,
        r#"<menu direction="vertical"><item href="https://example.com">A</item></menu>"#,
        r#"<social align="left"></social>"#,
    );
    assert!(findings(html).is_empty(), "{:?}", findings(html));
}

#[test]
fn the_older_names_are_fine() {
    let html = concat!(
        r##"<button size="tiny" href="#">Go</button>"##,
        r##"<button size="small" href="#">Go</button>"##,
        r##"<button size="large" href="#">Go</button>"##,
        r#"<code-box size="small">A1</code-box>"#,
        r#"<alert type="info">Hi</alert><alert type="error">Hi</alert>"#,
    );
    assert!(findings(html).is_empty(), "{:?}", findings(html));
}

#[test]
fn a_value_that_a_template_fills_in_is_not_judged() {
    let html = concat!(
        r##"<button size="{{ size }}" href="#">Go</button>"##,
        r##"<button color="<%= color %>" href="#">Go</button>"##,
        r#"<alert type="$kind$">Hi</alert>"#,
        r#"<callout color="*|COLOR|*">Hi</callout>"#,
    );
    assert!(findings(html).is_empty(), "{:?}", findings(html));
}

#[test]
fn an_attribute_without_a_value_is_not_judged() {
    let html = r##"<button size href="#">Go</button><callout color="">Hi</callout>"##;
    assert!(findings(html).is_empty(), "{:?}", findings(html));
}

#[test]
fn a_color_that_is_a_css_color_is_not_a_word_of_the_theme() {
    // `color` on a badge is a CSS color, which `invalid-color` checks.
    assert!(findings(r##"<badge color="#c0392b">New</badge>"##).is_empty());
    assert!(findings(r#"<badge color="success">New</badge>"#).is_empty());
}

#[test]
fn a_tag_inside_raw_is_not_judged() {
    let html = r##"<raw><button size="huge" href="#">Go</button></raw>"##;
    assert!(findings(html).is_empty(), "{:?}", findings(html));
}

#[test]
fn the_rule_can_be_turned_off() {
    let options = ValidateOptions {
        disabled: vec!["unknown-value".to_string()],
        ..ValidateOptions::default()
    };
    let found = validate::validate_source_with(
        r##"<button size="huge" href="#">Go</button>"##,
        &Config::default(),
        &options,
    );
    assert!(found.iter().all(|d| d.rule != "unknown-value"), "{found:?}");
}

// --- inky migrate ---

#[test]
fn migrate_writes_the_size_of_today_for_a_v1_class() {
    for (class, size) in [("tiny", "xs"), ("small", "sm"), ("large", "lg")] {
        let result = inky_core::migrate::migrate(&format!(
            r##"<button class="{class} alert" href="#">Go</button>"##
        ));
        assert!(
            result.html.contains(&format!(r#"size="{size}""#)),
            "{class}: {}",
            result.html
        );
        assert!(result.html.contains(r#"color="alert""#), "{}", result.html);
        assert!(!result.html.contains("class="), "{}", result.html);
    }
}

// --- An attribute that is kept on the output ---

#[test]
fn the_valign_of_a_column_is_in_the_catalog_and_stays_on_the_cell() {
    let valign = attribute("column", "valign");
    assert_eq!(valign.values, ["top", "middle", "bottom"]);
    assert_eq!(valign.default, Some("top"));

    let html = transform(r#"<row><column valign="middle">Hi</column></row>"#);
    assert!(html.contains(r#"valign="middle""#), "{html}");
}

#[test]
fn a_valign_that_a_column_does_not_take_is_reported() {
    let found =
        findings(r#"<container><row><column valign="center">Hi</column></row></container>"#);
    let diagnostic = found
        .iter()
        .find(|d| d.rule == "unknown-value")
        .expect("unknown-value");
    assert!(
        fix(diagnostic).contains("valign takes: top, middle, bottom."),
        "{}",
        fix(diagnostic)
    );
}
