//! `unknown-attribute`: an attribute on a component that the component does
//! not read. It is copied to the output and does nothing, so a misspelled
//! `color` or an invented `offset` gives an email that looks wrong with no
//! word about why.

use inky_core::validate::{self, Diagnostic, ValidateOptions};
use inky_core::Config;

fn unknown(html: &str) -> Vec<Diagnostic> {
    validate::validate_source_with(html, &Config::default(), &ValidateOptions::default())
        .into_iter()
        .filter(|d| d.rule == "unknown-attribute")
        .collect()
}

fn fix(diagnostic: &Diagnostic) -> &str {
    diagnostic.fix.as_deref().unwrap_or("")
}

#[test]
fn a_misspelled_attribute_is_reported_with_the_nearest_name() {
    let found = unknown(r##"<button colr="alert" href="#">Go</button>"##);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("<button>"),
        "{}",
        found[0].message
    );
    assert!(found[0].message.contains("colr"), "{}", found[0].message);
    assert!(fix(&found[0]).contains("color"), "{}", fix(&found[0]));
}

#[test]
fn the_finding_says_where_the_tag_is() {
    let found = unknown("<row>\n  <column colour=\"red\">Hi</column>\n</row>");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].line, found[0].column), (Some(2), Some(3)));
    assert_eq!(found[0].element.as_deref(), Some("<column colour=\"red\">"));
}

#[test]
fn an_attribute_with_no_near_name_lists_what_the_component_reads() {
    let found = unknown(r#"<column span="6">Hi</column>"#);
    assert_eq!(found.len(), 1, "{found:?}");
    for name in ["sm", "lg", "bg-color"] {
        assert!(fix(&found[0]).contains(name), "{}", fix(&found[0]));
    }
}

#[test]
fn an_offset_attribute_is_answered_with_the_class() {
    let found = unknown(r#"<column lg="8" offset="2">Hi</column>"#);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        fix(&found[0]).contains(r#"class="large-offset-2""#),
        "{}",
        fix(&found[0])
    );
}

#[test]
fn each_unknown_attribute_of_a_tag_is_a_finding() {
    let found = unknown(r#"<callout colour="primary" rounded>Hi</callout>"#);
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn the_attributes_a_component_reads_are_fine() {
    let html = concat!(
        r##"<row><column sm="12" lg="6" no-expander background="a.png" bg-color="#fff" bg-width="266" class="x">"##,
        r##"<button href="#" target="_blank" size="large" color="alert" expand radius="8" hollow bulletproof bg-color="#000" text-color="#fff" width="200" height="40">Go</button>"##,
        r#"<spacer height="16" sm="8" lg="24"></spacer>"#,
        r#"<divider spacing="10"></divider>"#,
        r#"<image src="a.png" alt="A" width="100" retina></image>"#,
        r#"</column></row>"#,
    );
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn a_v1_attribute_is_left_to_the_v1_rule() {
    let html = r#"<columns large="6" small="12">Hi</columns><spacer size="16"></spacer>"#;
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn html_attributes_are_fine() {
    let html = concat!(
        r#"<row id="top" style="color: red" dir="rtl" lang="ar" role="presentation" title="x">"#,
        r##"<column align="center" valign="top" width="200" bgcolor="#fff">Hi</column></row>"##,
        r#"<video src="a.mp4" controls autoplay loop muted playsinline></video>"#,
    );
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn data_and_aria_attributes_are_fine() {
    let html = r#"<callout data-id="7" aria-label="Note" aria-hidden="true">Hi</callout>"#;
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn attributes_of_a_script_framework_are_fine() {
    let html = r#"<callout :class="tone" @click="go" x-show="open" v-if="open" xml:lang="en">Hi</callout>"#;
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn a_tag_with_template_code_between_its_attributes_is_not_judged() {
    for html in [
        r##"<button href="#" {% if wide %}expand{% endif %}>Go</button>"##,
        r##"<button href="#" {{ attributes }}>Go</button>"##,
        r##"<button href="#" {{#if wide}}expand{{/if}}>Go</button>"##,
    ] {
        assert!(unknown(html).is_empty(), "{html}: {:?}", unknown(html));
    }
}

#[test]
fn an_html_element_is_not_judged() {
    let html = r#"<table colour="red"><tr><td offset="2">Hi</td></tr></table><p span="2">Hi</p>"#;
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn a_component_inside_raw_is_not_judged() {
    let html = r#"<raw><button colr="alert">Go</button></raw>"#;
    assert!(unknown(html).is_empty(), "{:?}", unknown(html));
}

#[test]
fn a_component_with_another_tag_name_is_judged_by_that_name() {
    let mut config = Config::default();
    config.components.button = "cta".to_string();
    let found = validate::validate_source_with(
        r##"<cta colr="alert" href="#">Go</cta>"##,
        &config,
        &ValidateOptions::default(),
    );
    let found: Vec<_> = found
        .iter()
        .filter(|d| d.rule == "unknown-attribute")
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("<cta>"), "{}", found[0].message);
}

#[test]
fn the_rule_can_be_turned_off() {
    let options = ValidateOptions {
        disabled: vec!["unknown-attribute".to_string()],
        ..ValidateOptions::default()
    };
    assert!(options.check().is_ok());
    let found = validate::validate_source_with(
        r#"<column colour="red">Hi</column>"#,
        &Config::default(),
        &options,
    );
    assert!(found.iter().all(|d| d.rule != "unknown-attribute"));
}

#[test]
fn a_bare_radius_or_rounded_on_a_button_names_the_variable() {
    // Both were style flags of one button. Every button now takes its
    // corners from `$button-radius`.
    for flag in ["radius", "rounded"] {
        let found = unknown(&format!(r##"<button {flag} href="#">Go</button>"##));
        assert_eq!(found.len(), 1, "{flag}: {found:?}");
        assert!(found[0].message.contains(flag), "{}", found[0].message);
        assert!(
            fix(&found[0]).contains("$button-radius"),
            "{}",
            fix(&found[0])
        );
    }
}

#[test]
fn a_radius_in_pixels_on_a_button_is_fine() {
    let found = unknown(r##"<button bulletproof radius="8" href="#">Go</button>"##);
    assert!(found.is_empty(), "{found:?}");
}
