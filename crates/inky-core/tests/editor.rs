//! The files that give an editor completion for the tags of Inky: custom
//! data for VS Code, web-types for the JetBrains editors.
#![cfg(feature = "serialize")]

use inky_core::{catalog, reference, Config};
use serde_json::Value;

fn components() -> Vec<catalog::ComponentInfo> {
    catalog::components(&Config::default())
}

fn named<'a>(list: &'a Value, name: &str) -> &'a Value {
    list.as_array()
        .expect("a list")
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn the_custom_data_has_every_tag_with_its_attributes() {
    let data: Value = serde_json::from_str(&reference::html_data(&components())).unwrap();
    assert_eq!(data["version"], 1.1);
    assert_eq!(data["tags"].as_array().unwrap().len(), components().len());

    let button = named(&data["tags"], "button");
    assert_eq!(button["description"]["kind"], "markdown");
    let description = button["description"]["value"].as_str().unwrap();
    assert!(description.contains("```html\n<button"), "{description}");

    // An attribute that takes one of a few words offers them.
    let size = named(&button["attributes"], "size");
    let words: Vec<&str> = size["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    assert_eq!(words, ["xs", "sm", "md", "lg"]);
    assert!(size["description"]["value"]
        .as_str()
        .unwrap()
        .ends_with("Default: `md`."));

    // An attribute without a value is completed without `=""`.
    assert_eq!(named(&button["attributes"], "expand")["valueSet"], "v");
    // An attribute that takes any text offers nothing.
    assert!(named(&button["attributes"], "href").get("values").is_none());
}

#[test]
fn the_web_types_have_every_tag_with_its_attributes() {
    let types: Value = serde_json::from_str(&reference::web_types(&components(), "2.0.0")).unwrap();
    assert_eq!(types["name"], "@foundation/inky");
    assert_eq!(types["version"], "2.0.0");
    assert_eq!(types["description-markup"], "markdown");
    let elements = &types["contributions"]["html"]["elements"];
    assert_eq!(elements.as_array().unwrap().len(), components().len());

    let button = named(elements, "button");
    let size = named(&button["attributes"], "size");
    assert_eq!(size["default"], "md");
    assert_eq!(size["values"][1]["name"], "sm");
    assert_eq!(
        named(&button["attributes"], "expand")["value"]["kind"],
        "no-value"
    );
    // A default that is a description of the value is not a value.
    let column = named(elements, "column");
    assert!(named(&column["attributes"], "lg").get("default").is_none());
}
