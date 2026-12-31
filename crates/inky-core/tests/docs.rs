//! The component reference (`docs/components.md`) shows the attributes of
//! each component in a table. The tables are written from the registry, so
//! the reference cannot say another thing than the renderer does.
//!
//! A table is the text between `<!-- attributes: TAG -->` and
//! `<!-- /attributes -->`. `bin/sync-docs.sh` writes them; this test fails
//! when one is not what the registry says.

use inky_core::catalog::{self, ComponentInfo};
use inky_core::{reference, Config};
use std::path::PathBuf;

const CLOSE: &str = "<!-- /attributes -->";

fn reference_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/components.md")
}

/// The reference with the line ends of the repository. Git on Windows
/// checks a text file out with CRLF line ends, and the registry writes LF.
/// `None` when the crate has no documentation beside it, as published.
fn read_reference() -> Option<String> {
    let document = std::fs::read_to_string(reference_path()).ok()?;
    Some(document.replace("\r\n", "\n"))
}

fn open(tag: &str) -> String {
    format!("<!-- attributes: {tag} -->")
}

/// A component with more attributes than `class` has a table. One with
/// `class` alone is described in a line of text.
fn needs_table(component: &ComponentInfo) -> bool {
    component.attributes.iter().any(|a| a.name != "class")
}

/// The document with the table of every component written from the
/// registry, and the tags of the components that have no place for one.
fn with_tables(document: &str, components: &[ComponentInfo]) -> (String, Vec<String>) {
    let mut out = document.to_string();
    let mut missing = Vec::new();
    for component in components {
        let open = open(&component.tag);
        let Some(start) = out.find(&open) else {
            if needs_table(component) {
                missing.push(component.tag.clone());
            }
            continue;
        };
        let body = start + open.len();
        let end = body
            + out[body..]
                .find(CLOSE)
                .unwrap_or_else(|| panic!("{open} is not closed"));
        out.replace_range(
            body..end,
            &format!("\n{}", reference::attribute_table(component)),
        );
    }
    (out, missing)
}

#[test]
fn the_attribute_tables_of_the_reference_are_those_of_the_registry() {
    let Some(document) = read_reference() else {
        return;
    };
    let components = catalog::components(&Config::default());
    let (expected, missing) = with_tables(&document, &components);
    assert!(
        missing.is_empty(),
        "docs/components.md has no `<!-- attributes: TAG -->` block for: {}",
        missing.join(", ")
    );
    if std::env::var_os("INKY_UPDATE_DOCS").is_some() {
        if expected != document {
            std::fs::write(reference_path(), &expected).expect("write docs/components.md");
        }
        return;
    }
    assert!(
        expected == document,
        "docs/components.md does not show what the registry says. Run bin/sync-docs.sh. First difference:\n{}",
        first_difference(&document, &expected)
    );
}

#[test]
fn the_reference_names_the_number_of_components() {
    let Some(document) = read_reference() else {
        return;
    };
    let count = catalog::components(&Config::default()).len();
    assert!(
        document.contains(&format!("all {count} Inky components")),
        "the description of docs/components.md does not say `all {count} Inky components`"
    );
}

fn first_difference(found: &str, expected: &str) -> String {
    found
        .lines()
        .zip(expected.lines())
        .enumerate()
        .find(|(_, (a, b))| a != b)
        .map(|(n, (a, b))| format!("line {}:\n  is:        {a}\n  should be: {b}", n + 1))
        .unwrap_or_else(|| "the documents differ in length".to_string())
}

#[test]
fn a_table_names_the_default_and_the_values_of_an_attribute() {
    let components = catalog::components(&Config::default());
    let button = components.iter().find(|c| c.tag == "button").unwrap();
    let table = reference::attribute_table(button);
    assert!(table.starts_with("| Attribute | Default | Description |\n|---"));
    assert!(
        table.contains(
            "| `size` | `md` | The size of the button. Values: `xs`, `sm`, `md`, `lg`. |"
        ),
        "{table}"
    );
    assert!(table.contains("| `href` | -- | "), "{table}");
    // A default that is a description is text, and a variable is code.
    let column = components.iter().find(|c| c.tag == "column").unwrap();
    assert!(
        reference::attribute_table(column).contains("| `lg` | an equal share of the row | "),
        "{}",
        reference::attribute_table(column)
    );
    assert!(table.contains("the variable `$button-radius`"), "{table}");
}
