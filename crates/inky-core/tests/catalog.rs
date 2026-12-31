//! The component catalog is what a tool or an agent reads to learn the
//! language, so it must match what the engine really does.

use inky_core::catalog::{self, ComponentInfo};
use inky_core::validate::{self, Severity, ValidateOptions};
use inky_core::{Config, Inky};

fn all() -> Vec<ComponentInfo> {
    catalog::components(&Config::default())
}

fn tags() -> Vec<String> {
    all().into_iter().map(|c| c.tag).collect()
}

#[test]
fn every_component_tag_is_in_the_catalog_once() {
    let config = Config::default();
    let tags = tags();
    let mut expected: Vec<&str> = config.components.all_tags();
    expected.push(&config.components.image);
    expected.push("raw");
    for tag in expected {
        // Other names of a tag are listed on its component, not as their own entry
        if tag == "columns" || tag == "h-line" || tag == "hr" || tag == "preview" {
            continue;
        }
        assert_eq!(
            tags.iter().filter(|t| t.as_str() == tag).count(),
            1,
            "<{tag}> must be in the catalog once"
        );
    }
}

#[test]
fn other_names_of_a_tag_are_listed_on_its_component() {
    let by_tag = |tag: &str| all().into_iter().find(|c| c.tag == tag).unwrap();
    assert_eq!(by_tag("column").aliases, ["columns"]);
    assert_eq!(by_tag("divider").aliases, ["h-line", "hr"]);
    assert_eq!(by_tag("preheader").aliases, ["preview"]);
    assert!(by_tag("button").aliases.is_empty());
}

#[test]
fn every_other_name_is_transformed_too() {
    let inky = Inky::new();
    for component in all() {
        for alias in &component.aliases {
            let example = component
                .example
                .replace(&format!("<{}", component.tag), &format!("<{alias}"));
            let example = example.replace(&format!("</{}>", component.tag), &format!("</{alias}>"));
            assert!(example.contains(&format!("<{alias}")));
            let output = inky.transform(&example);
            assert!(
                !output.contains(&format!("<{alias}")),
                "<{alias}>: {output}"
            );
        }
    }
}

#[test]
fn the_tags_that_are_also_html_elements_are_marked() {
    let mut marked: Vec<String> = all()
        .into_iter()
        .filter(|c| c.html_element)
        .map(|c| c.tag)
        .collect();
    marked.sort();
    assert_eq!(marked, ["blockquote", "button", "center", "menu", "video"]);
}

#[test]
fn the_components_that_v1_does_not_have_are_marked() {
    let mut v2: Vec<String> = all()
        .into_iter()
        .filter(|c| c.since == "v2")
        .map(|c| c.tag)
        .collect();
    v2.sort();
    assert_eq!(
        v2,
        [
            "accordion",
            "accordion-item",
            "alert",
            "badge",
            "blockquote",
            "card",
            "code-box",
            "data-table",
            "divider",
            "hero",
            "image",
            "not-outlook",
            "outlook",
            "page",
            "preheader",
            "social",
            "social-link",
            "video",
        ]
    );
}

#[test]
fn every_example_is_transformed_and_has_no_errors() {
    let inky = Inky::new();
    let options = ValidateOptions {
        fragment: true,
        ..ValidateOptions::default()
    };
    for component in all() {
        assert!(
            component.example.contains(&format!("<{}", component.tag)),
            "the example of <{}> does not use it",
            component.tag
        );
        let output = inky.transform(component.example);
        if component.tag != "raw" {
            assert!(
                !output.contains(&format!("<{}>", component.tag))
                    && !output.contains(&format!("<{} ", component.tag))
                    || component.html_element,
                "<{}> was not transformed: {output}",
                component.tag
            );
        }
        let problems: Vec<_> =
            validate::validate_with(component.example, &Config::default(), &options)
                .into_iter()
                .filter(|d| {
                    d.severity == Severity::Error
                        || d.rule == "unknown-tag"
                        || d.rule == "v1-syntax"
                })
                .collect();
        assert!(
            problems.is_empty(),
            "the example of <{}> has problems: {problems:?}",
            component.tag
        );
    }
}

#[test]
fn every_attribute_an_example_uses_is_documented() {
    let attr = regex::Regex::new(r#"\s([a-z][a-z-]*)(?:=|\s|>)"#).unwrap();
    let values = regex::Regex::new(r#"="[^"]*""#).unwrap();
    for component in all() {
        let open = format!("<{}", component.tag);
        let Some(start) = component.example.find(&open) else {
            continue;
        };
        let tag = &component.example[start..];
        let tag = &tag[..=tag.find('>').unwrap()];
        // Words inside a quoted value are not attribute names
        let tag = values.replace_all(tag, "=\"\"");
        for capture in attr.captures_iter(&tag) {
            let name = &capture[1];
            assert!(
                component.attributes.iter().any(|a| a.name == name),
                "<{}> example uses {name}, which its attribute list does not have",
                component.tag
            );
        }
    }
}

#[test]
fn every_component_has_a_summary_and_documented_attributes() {
    for component in all() {
        assert!(!component.summary.is_empty(), "<{}>", component.tag);
        for attribute in component.attributes {
            assert!(
                !attribute.description.is_empty(),
                "<{}> {}",
                component.tag,
                attribute.name
            );
        }
    }
}

#[test]
fn a_renamed_component_is_listed_under_its_new_name() {
    let mut config = Config::default();
    config.components.button = "btn".into();
    let tags: Vec<String> = catalog::components(&config)
        .into_iter()
        .map(|c| c.tag)
        .collect();
    assert!(tags.contains(&"btn".to_string()));
    assert!(!tags.contains(&"button".to_string()));
}

#[test]
fn every_example_passes_validation() {
    use inky_core::validate::{self, ValidateOptions};
    let config = Config::default();
    let options = ValidateOptions {
        fragment: true,
        ..Default::default()
    };
    for component in catalog::components(&config) {
        let diags = validate::validate_with(component.example, &config, &options);
        let found: Vec<String> = diags
            .iter()
            .map(|d| format!("{}: {}", d.rule, d.message))
            .collect();
        assert!(found.is_empty(), "<{}> example: {found:?}", component.tag);
    }
}
