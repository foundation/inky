//! The catalog in the shapes other tools read: a Markdown table for the
//! component reference, and the two files that give an editor completion
//! for the tags and attributes of Inky. All three come from the registry,
//! as the renderer and the validator do, so they cannot say another thing.

use crate::catalog::{AttributeInfo, ComponentInfo};

/// Where the component reference is on the web.
const REFERENCE_URL: &str = "https://www.foundationcss.com/inky/components/";

/// The attributes of a component as a Markdown table, the way the
/// component reference shows them.
pub fn attribute_table(component: &ComponentInfo) -> String {
    let mut table = String::from(
        "| Attribute | Default | Description |\n|-----------|---------|-------------|\n",
    );
    for attribute in &component.attributes {
        table.push_str(&format!(
            "| `{}` | {} | {} |\n",
            attribute.name,
            default_cell(attribute),
            description_cell(attribute),
        ));
    }
    table
}

/// A default that is a value is code; one that is a description of the
/// value ("the color of the platform") is text.
fn default_cell(attribute: &AttributeInfo) -> String {
    match attribute.default {
        None => "--".to_string(),
        Some(default) if default.contains(' ') => default.to_string(),
        Some(default) => format!("`{default}`"),
    }
}

fn description_cell(attribute: &AttributeInfo) -> String {
    let mut cell = markdown(attribute.description);
    if !attribute.values.is_empty() {
        let words: Vec<String> = attribute.values.iter().map(|v| format!("`{v}`")).collect();
        let label = if words.len() == 1 { "Value" } else { "Values" };
        cell.push_str(&format!(" {label}: {}.", words.join(", ")));
    }
    cell
}

/// A description of the registry as Markdown: a variable (`$button-radius`)
/// and a tag (`<th>`) become code, and a `|` does not end the cell of a
/// table.
fn markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    while let Some(at) = rest.find(['$', '<', '|']) {
        out.push_str(&rest[..at]);
        let token = &rest[at..];
        let end = match token.as_bytes()[0] {
            b'$' if token[1..].starts_with(|c: char| c.is_ascii_alphabetic()) => {
                1 + name_length(&token[1..])
            }
            b'<' => match token.find('>') {
                Some(close) if name_length(&token[1..]) == close - 1 && close > 1 => close + 1,
                _ => 1,
            },
            _ => 1,
        };
        match &token[..end] {
            "|" => out.push_str("\\|"),
            word if word.len() > 1 => out.push_str(&format!("`{word}`")),
            other => out.push_str(other),
        }
        rest = &token[end..];
    }
    out.push_str(rest);
    out
}

/// The length of the name at the start of `text`: letters, digits and
/// hyphens, without a hyphen at the end.
fn name_length(text: &str) -> usize {
    let length = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .unwrap_or(text.len());
    text[..length].trim_end_matches('-').len()
}

#[cfg(feature = "serialize")]
mod editor {
    use super::*;
    use serde_json::{json, Value};

    /// What a tag is for, with its example, as Markdown.
    fn tag_description(component: &ComponentInfo) -> String {
        format!(
            "{}\n\n```html\n{}\n```",
            markdown(component.summary),
            component.example
        )
    }

    /// What an attribute is for, with its default.
    fn attribute_description(attribute: &AttributeInfo) -> String {
        let description = markdown(attribute.description);
        match attribute.default {
            Some(default) if default.contains(' ') => format!("{description} Default: {default}."),
            Some(default) => format!("{description} Default: `{default}`."),
            None => description,
        }
    }

    fn values(attribute: &AttributeInfo) -> Vec<Value> {
        attribute
            .values
            .iter()
            .map(|value| json!({ "name": value }))
            .collect()
    }

    /// The custom data of VS Code and the editors built on it
    /// (`html.customData`).
    pub fn html_data(components: &[ComponentInfo]) -> String {
        let tags: Vec<Value> = components
            .iter()
            .map(|component| {
                let attributes: Vec<Value> = component
                    .attributes
                    .iter()
                    .map(|attribute| {
                        let mut entry = json!({
                            "name": attribute.name,
                            "description": {
                                "kind": "markdown",
                                "value": attribute_description(attribute),
                            },
                        });
                        if attribute.bare {
                            // The value set of an attribute without a value.
                            entry["valueSet"] = json!("v");
                        } else if !attribute.values.is_empty() {
                            entry["values"] = Value::Array(values(attribute));
                        }
                        entry
                    })
                    .collect();
                json!({
                    "name": component.tag,
                    "description": { "kind": "markdown", "value": tag_description(component) },
                    "attributes": attributes,
                    "references": [{ "name": "Inky component reference", "url": REFERENCE_URL }],
                })
            })
            .collect();
        pretty(&json!({ "version": 1.1, "tags": tags }))
    }

    /// The web-types of the JetBrains editors (PhpStorm, WebStorm).
    /// `version` is the version of Inky the list is of.
    pub fn web_types(components: &[ComponentInfo], version: &str) -> String {
        let elements: Vec<Value> = components
            .iter()
            .map(|component| {
                let attributes: Vec<Value> = component
                    .attributes
                    .iter()
                    .map(|attribute| {
                        let mut entry = json!({
                            "name": attribute.name,
                            "description": attribute_description(attribute),
                        });
                        if attribute.bare {
                            entry["value"] = json!({ "kind": "no-value", "type": "boolean" });
                        } else {
                            entry["value"] = json!({ "kind": "plain", "type": "string" });
                            if !attribute.values.is_empty() {
                                entry["values"] = Value::Array(values(attribute));
                            }
                        }
                        if let Some(default) = attribute.default.filter(|d| !d.contains(' ')) {
                            entry["default"] = json!(default);
                        }
                        entry
                    })
                    .collect();
                json!({
                    "name": component.tag,
                    "description": tag_description(component),
                    "doc-url": REFERENCE_URL,
                    "attributes": attributes,
                })
            })
            .collect();
        pretty(&json!({
            "$schema": "https://raw.githubusercontent.com/JetBrains/web-types/master/schema/web-types.json",
            "name": "@foundation/inky",
            "version": version,
            "description-markup": "markdown",
            "contributions": { "html": { "elements": elements } },
        }))
    }

    fn pretty(value: &Value) -> String {
        let mut text = serde_json::to_string_pretty(value).expect("a JSON value");
        text.push('\n');
        text
    }
}

#[cfg(feature = "serialize")]
pub use editor::{html_data, web_types};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variable_and_a_tag_are_code() {
        assert_eq!(
            markdown("The other clients take the variable $button-radius."),
            "The other clients take the variable `$button-radius`."
        );
        assert_eq!(
            markdown("One section of an <accordion>."),
            "One section of an `<accordion>`."
        );
        assert_eq!(markdown("Costs $5 or a < b | c"), "Costs $5 or a < b \\| c");
        assert_eq!(
            markdown("Ends with $badge-color."),
            "Ends with `$badge-color`."
        );
    }
}
