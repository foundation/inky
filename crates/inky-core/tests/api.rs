//! Inky as text in, text out: what the C library and the WebAssembly module
//! pass through. One implementation, so every language gets the same answer.
#![cfg(all(feature = "pipeline", feature = "serialize"))]

use inky_core::{api, InkyError};
use serde_json::{json, Value};

fn parsed(text: String) -> Value {
    serde_json::from_str(&text).expect("not JSON")
}

// --- data merge ---

#[test]
fn data_is_merged_before_the_transform() {
    let html = api::transform_with_data("<p>Hi {{ name }}</p>", r#"{"name": "Ada"}"#).unwrap();
    assert!(html.contains("<p>Hi Ada</p>"), "{html}");
}

#[test]
fn an_empty_list_of_data_is_no_data() {
    // PHP writes an empty array as a JSON list.
    for none in ["[]", "{}", "null"] {
        let html = api::transform_with_data("<p>Hi {{ name }}there</p>", none).unwrap();
        assert!(html.contains("<p>Hi there</p>"), "{none}: {html}");
    }
}

#[test]
fn data_that_is_not_json_is_an_error() {
    let result = api::transform_with_data("<p>Hi {{ name }}</p>", "{not json");
    assert!(matches!(result, Err(InkyError::Data(_))), "{result:?}");
}

#[test]
fn a_template_that_does_not_parse_is_an_error() {
    let result = api::transform_with_data("<p>{% if %}</p>", "{}");
    assert!(matches!(result, Err(InkyError::Template(_))), "{result:?}");
}

// --- validation ---

fn validate(html: &str, options: Option<&str>) -> Value {
    parsed(api::validate_with_options(html, options))
}

fn rules(envelope: &Value) -> Vec<String> {
    envelope["diagnostics"]
        .as_array()
        .expect("no diagnostics")
        .iter()
        .map(|d| d["rule"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn validation_without_options_uses_the_defaults() {
    for none in [None, Some(""), Some("  "), Some("{}"), Some("[]")] {
        let envelope = validate("<callout>Hi</callout>", none);
        assert_eq!(envelope["ok"], true, "{none:?}: {envelope}");
        assert!(rules(&envelope).contains(&"missing-container".to_string()));
    }
}

#[test]
fn validation_options_turn_rules_off() {
    let envelope = validate(
        r#"<callout><img src="a.png" width="10"></callout>"#,
        Some(r#"{"fragment": true, "disable": ["missing-alt"]}"#),
    );
    assert_eq!(envelope["ok"], true);
    assert!(!rules(&envelope).contains(&"missing-container".to_string()));
    assert!(!rules(&envelope).contains(&"missing-alt".to_string()));
}

#[test]
fn a_validation_option_of_the_wrong_kind_is_refused() {
    // A rule that was meant to be off must not stay on without a word.
    for (options, word) in [
        (r#"{"disable": "missing-alt"}"#, "disable"),
        (r#"{"disable": [1]}"#, "disable"),
        (r#"{"fragment": "yes"}"#, "fragment"),
        (r#"{"columns": 0}"#, "columns"),
        (r#"{"columns": -1}"#, "columns"),
        (r#"{"columns": "12"}"#, "columns"),
        (r#"{"disable": ["nope"]}"#, "nope"),
    ] {
        let envelope = validate("<p>x</p>", Some(options));
        assert_eq!(envelope["ok"], false, "{options}");
        let error = envelope["error"].as_str().unwrap();
        assert!(error.contains(word), "{options}: {error}");
    }
}

#[test]
fn validation_options_that_are_not_json_are_refused() {
    let envelope = validate("<p>x</p>", Some("{not json"));
    assert_eq!(envelope["ok"], false);
    assert!(envelope["error"]
        .as_str()
        .unwrap()
        .starts_with("Invalid options JSON:"));
}

#[test]
fn the_column_count_reaches_the_grid_rules() {
    let html = r#"<container><row><column lg="14">A</column></row></container>"#;
    let twelve = parsed(api::validate(html, None));
    let sixteen = parsed(api::validate(html, Some(16)));
    let has = |list: &Value, rule: &str| list.as_array().unwrap().iter().any(|d| d["rule"] == rule);
    assert!(has(&twelve, "column-size"), "{twelve}");
    assert!(!has(&sixteen, "column-size"), "{sixteen}");
}

// --- build ---

fn build(html: &str, options: Option<&str>) -> Value {
    parsed(api::build(html, None, options))
}

const PLAIN: &str = r#"{"framework_css": false, "inline_css": false}"#;

#[test]
fn a_build_answers_with_the_html_the_warnings_and_the_components() {
    let envelope = build(
        "<callout>A</callout><blockquote>Q</blockquote>",
        Some(PLAIN),
    );
    assert_eq!(envelope["ok"], true, "{envelope}");
    assert!(envelope["html"]
        .as_str()
        .unwrap()
        .contains(r#"class="callout""#));
    assert_eq!(envelope["warnings"], json!([]));
    assert_eq!(
        envelope["components"],
        json!([
            {"tag": "callout", "count": 1, "html_element": false},
            {"tag": "blockquote", "count": 1, "html_element": true},
        ])
    );
    // Only these keys: a build does not validate.
    let mut keys: Vec<&String> = envelope.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["components", "html", "ok", "warnings"]);
}

#[test]
fn a_build_merges_data_and_makes_plain_text_when_asked() {
    let envelope = build(
        "<p>Hi {{ name }}</p>",
        Some(
            r#"{"framework_css": false, "inline_css": false, "plain_text": true, "data": {"name": "Joe"}}"#,
        ),
    );
    assert_eq!(envelope["ok"], true, "{envelope}");
    assert!(envelope["html"].as_str().unwrap().contains("Hi Joe"));
    assert!(envelope["text"].as_str().unwrap().contains("Hi Joe"));
}

#[test]
fn build_options_of_the_wrong_kind_are_refused() {
    for (options, word) in [
        ("{not json", "Invalid options JSON:"),
        (r#"{"framework_css": "tiny"}"#, "tiny"),
        (r#"{"framework_css": 3}"#, "framework_css"),
        (r#"{"variables": "red"}"#, "variables"),
        (r#"{"variables": {"primary-color": true}}"#, "primary-color"),
        (
            r#"{"variables": {"primary-color": "red; @import 'x'"}}"#,
            "primary-color",
        ),
    ] {
        let envelope = build("<p>x</p>", Some(options));
        assert_eq!(envelope["ok"], false, "{options}");
        let error = envelope["error"].as_str().unwrap();
        assert!(error.contains(word), "{options}: {error}");
    }
}

#[test]
fn a_build_option_it_does_not_know_is_a_warning() {
    let built = build(
        "<p>x</p>",
        Some(r#"{"dark_mode": false, "framwork_css": "none", "fragment": true}"#),
    );
    assert_eq!(built["ok"], true, "{built}");
    let warnings: Vec<&str> = built["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect();
    assert_eq!(
        warnings,
        [
            "Unknown build option 'dark_mode'. It was ignored.",
            "Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored.",
        ]
    );
}

#[test]
fn a_misspelled_variable_in_a_scss_block_is_a_warning() {
    let built = build(
        r#"<style type="text/scss">$buton-radius: 9px;</style><button href="https://example.com">Go</button>"#,
        Some(r#"{"fragment": true}"#),
    );
    assert_eq!(built["ok"], true, "{built}");
    assert_eq!(
        built["warnings"],
        json!([
            "The SCSS of the template sets $buton-radius and does not read it. The stylesheet has no variable 'buton-radius'. Did you mean 'button-radius'? For the list, run `inky variables` or call variables()"
        ])
    );
}

#[test]
fn a_scss_block_that_sets_a_variable_of_the_stylesheet_has_no_warning() {
    let built = build(
        r#"<style type="text/scss">$brand: #123456; $primary-color: $brand; $button-radius: 9px;</style><button href="https://example.com">Go</button>"#,
        Some(r#"{"fragment": true}"#),
    );
    assert_eq!(built["warnings"], json!([]), "{built}");
}

#[test]
fn the_later_of_two_scss_blocks_wins() {
    // The layout has the block of the head and a mail has the block of
    // the body, so a mail can change the theme of its layout.
    let built = build(
        r#"<html><head><style type="text/scss">$primary-color: #111111;</style></head><body><style type="text/scss">$primary-color: #222222;</style><button href="https://example.com">Go</button></body></html>"#,
        None,
    );
    let html = built["html"].as_str().unwrap();
    assert!(html.contains("#222"), "{html}");
    assert!(!html.contains("#111"), "{html}");
}

#[test]
fn a_scss_block_without_a_final_semicolon_sets_its_variable() {
    let built = build(
        r#"<html><head><style type="text/scss">$primary-color: #7c2d12</style></head><body><button href="https://example.com">Go</button></body></html>"#,
        None,
    );
    let html = built["html"].as_str().unwrap();
    assert!(html.contains("#7c2d12"), "{html}");
    assert_eq!(built["warnings"], json!([]), "{built}");
}

#[test]
fn a_scss_block_with_another_attribute_sets_its_variable() {
    let built = build(
        r#"<html><head><style id="theme" type="text/scss">$primary-color: #7c2d12;</style></head><body><button href="https://example.com">Go</button></body></html>"#,
        None,
    );
    let html = built["html"].as_str().unwrap();
    assert!(html.contains("#7c2d12"), "{html}");
    assert!(!html.contains("$primary-color"), "{html}");
}

// --- what the Sass compiler says ---

const THREE_VARIABLES: &str = r##"{"variables": {"primary-color": "#2563eb", "button-color": "#ffffff", "dark-mode": "false"}}"##;

fn sass_error(html: &str) -> String {
    let envelope = build(html, Some(THREE_VARIABLES));
    assert_eq!(envelope["ok"], false, "{envelope}");
    let error = envelope["error"].as_str().unwrap().to_string();
    // Inky's own entry file, its path and its marker rule are not the
    // author's to read.
    for own in ["__entry", "embedded", "inky-framework-begins"] {
        assert!(!error.contains(own), "{own} in: {error}");
    }
    error
}

#[test]
fn a_sass_error_names_the_line_of_the_block() {
    // The variables of the build are written before the block, and they
    // are not lines of the block.
    let error = sass_error("<style type=\"text/scss\">\n$a: 1;\n$c: {\n</style><p>x</p>");
    assert!(error.contains("Expected expression"), "{error}");
    assert!(error.contains("line 3 of the SCSS block"), "{error}");
    assert!(error.contains("3 │ $c: {"), "{error}");
}

#[test]
fn a_sass_error_names_the_block_when_there_are_two() {
    let error = sass_error(
        "<style type=\"text/scss\">$a: 1;\n$b: 2;</style><p>x</p><style type=\"text/scss\">$c: {\n</style>",
    );
    assert!(error.contains("line 1 of SCSS block 2"), "{error}");
    // The line is shown as the author wrote it.
    assert!(error.contains("1 │ $c: {"), "{error}");
}

#[test]
fn a_sass_error_after_the_last_block_is_at_the_end_of_the_scss() {
    let error = sass_error("<style type=\"text/scss\">.mine { color: red;</style><p>x</p>");
    assert!(error.contains("the end of the SCSS"), "{error}");
}

#[test]
fn a_value_the_stylesheet_cannot_use_names_the_file_of_inky() {
    let error = sass_error("<style type=\"text/scss\">$global-gutter: blue;</style><p>x</p>");
    assert!(error.contains("settings/_settings.scss"), "{error}");
    assert!(error.contains("value of a variable"), "{error}");
}

#[test]
fn what_the_sass_says_with_warn_and_debug_is_a_warning_of_the_build() {
    let html = "<style type=\"text/scss\">\n@warn \"the theme is old\";\n@debug 1px + 2px;\n</style><p>x</p>";
    for round in ["first build", "same Sass again"] {
        let built = build(html, Some(THREE_VARIABLES));
        assert_eq!(
            built["warnings"],
            json!([
                "Sass @warn in line 2 of the SCSS block: the theme is old",
                "Sass @debug in line 3 of the SCSS block: 3px",
            ]),
            "{round}"
        );
    }
}

#[test]
fn every_build_option_and_the_data_are_known() {
    let built = build(
        "<p>{{ a }}</p>",
        Some(
            r#"{"columns": 12, "hybrid": false, "bulletproof_buttons": false, "inline_css": true,
                "framework_css": "none", "variables": {}, "components_dir": "components",
                "fragment": true, "plain_text": false, "disable_rules": [], "data": {"a": "b"}}"#,
        ),
    );
    assert_eq!(built["warnings"], json!([]), "{built}");
}

#[test]
fn a_build_that_fails_still_names_the_options_it_does_not_know() {
    let built = build(
        "<p>x</p>",
        Some(r#"{"no_such_option": 1, "variables": {"no-such-variable": "1"}}"#),
    );
    assert_eq!(built["ok"], false, "{built}");
    assert_eq!(
        built["warnings"][0],
        "Unknown build option 'no_such_option'. It was ignored."
    );
}

#[test]
fn a_build_accepts_an_empty_list_where_an_object_is_meant() {
    // A language with one array type sends `[]` for "nothing".
    assert_eq!(build("<p>x</p>", Some("[]"))["ok"], true);
    assert_eq!(build("<p>x</p>", Some(r#"{"variables": []}"#))["ok"], true);
}

#[test]
fn a_build_that_fails_answers_with_the_error_and_the_warnings() {
    let envelope = build(
        r#"<link rel="stylesheet" href="nope.scss"><style type="text/scss">$broken: {</style><p>x</p>"#,
        None,
    );
    assert_eq!(envelope["ok"], false);
    assert!(envelope["error"]
        .as_str()
        .unwrap()
        .starts_with("SCSS compilation failed:"));
    assert!(envelope["warnings"].is_array());
}

// --- lists ---

// --- build with files from memory ---

struct Files(std::collections::HashMap<&'static str, &'static str>);

impl inky_core::include::IncludeResolver for Files {
    fn resolve(&self, path: &str) -> Result<String, InkyError> {
        self.0
            .get(path)
            .map(|content| content.to_string())
            .ok_or_else(|| InkyError::Include(format!("No file named {path}")))
    }
}

#[test]
fn a_build_reads_its_files_through_a_resolver() {
    let files = Files(std::collections::HashMap::from([
        ("shell.inky", "<main><yield></main>"),
        ("header.inky", "<h1>$title$</h1>"),
    ]));
    let html =
        r#"<layout src="shell.inky"><include src="header.inky" title="News"><callout>A</callout>"#;
    let envelope = parsed(api::build_with_files(html, Some(&files), Some(PLAIN)));

    assert_eq!(envelope["ok"], true, "{envelope}");
    let html = envelope["html"].as_str().unwrap();
    assert!(html.contains("<main>"), "{html}");
    assert!(html.contains("<h1>News</h1>"), "{html}");
    assert_eq!(
        envelope["components"],
        json!([{"tag": "callout", "count": 1, "html_element": false}])
    );
}

#[test]
fn a_build_names_a_file_that_the_resolver_does_not_have() {
    let files = Files(std::collections::HashMap::new());
    let envelope = parsed(api::build_with_files(
        r#"<layout src="nope.inky"><p>x</p>"#,
        Some(&files),
        Some(PLAIN),
    ));
    assert_eq!(envelope["ok"], false);
    assert_eq!(
        envelope["error"],
        "Failed to load layout 'nope.inky': No file named nope.inky"
    );
}

#[test]
fn migration_details_are_the_html_the_changes_and_the_notes() {
    let details = parsed(api::migrate_with_details(
        "<columns><blockquote>Q</blockquote></columns>",
    ));
    assert!(details["html"].as_str().unwrap().contains("<column>"));
    assert_eq!(details["changes"].as_array().unwrap().len(), 1);
    assert!(details["notes"][0]
        .as_str()
        .unwrap()
        .contains("<blockquote>"));
}

#[test]
fn the_variables_are_a_list() {
    let variables = parsed(api::variables());
    let primary = variables
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "primary-color")
        .expect("primary-color");
    assert_eq!(
        *primary,
        json!({"name": "primary-color", "default": "#1a73b5", "group": "Global"})
    );
    let dark = variables
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "dark-font-color")
        .expect("dark-font-color");
    assert_eq!(dark["description"], "The color of text.");
}

#[test]
fn the_components_and_the_rules_are_lists() {
    let components = parsed(api::components());
    assert!(components
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["tag"] == "button"));
    let used = parsed(api::components_used("<callout>A</callout>"));
    assert_eq!(
        used,
        json!([{"tag": "callout", "count": 1, "html_element": false}])
    );
    let rules = parsed(api::rules());
    assert!(rules
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "missing-alt"));
}

#[test]
fn a_build_can_give_the_leftover_css_apart_from_the_html() {
    let html = r##"<p>Hello <badge color="#136933">ok</badge></p>"##;
    let options = r#"{"fragment": true, "framework_css": "components", "separate_css": true, "trim_css": true}"#;
    let built = build(html, Some(options));
    assert_eq!(built["ok"], true);
    assert_eq!(built["warnings"], json!([]));
    assert!(!built["html"].as_str().unwrap().contains("<style"));
    let css = built["css"].as_str().expect("css");
    assert!(!css.contains("small-"), "{css}");

    let together = build(html, Some(r#"{"fragment": true}"#));
    assert!(together.get("css").is_none());
}
