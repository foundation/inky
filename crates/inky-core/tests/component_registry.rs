//! One table says what the components are: their names, the attributes they
//! read and how they are shown in the catalog. The engine, the catalog and
//! the validator read that table, so a name or an attribute means the same
//! thing to each of them.

use inky_core::catalog::{self, ComponentInfo};
use inky_core::{ComponentNames, Config, Inky};

fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

fn in_catalog(config: &Config, tag: &str) -> ComponentInfo {
    catalog::components(config)
        .into_iter()
        .find(|c| c.tag == tag)
        .unwrap_or_else(|| panic!("<{tag}> is not in the catalog"))
}

// --- attributes ---

#[test]
fn an_attribute_a_component_does_not_read_is_kept() {
    // `id` and `title` are read by other components, not by the row.
    let out = transform(r#"<row id="intro" title="Intro"></row>"#);
    let table = &out[..out.find('>').unwrap()];
    assert!(table.contains(r#" id="intro""#), "{out}");
    assert!(table.contains(r#" title="Intro""#), "{out}");
}

#[test]
fn a_column_keeps_its_align_as_it_did_in_v1() {
    let out = transform(r#"<row><column lg="4" valign="middle" align="center">A</column></row>"#);
    assert!(
        out.contains(
            r#"<th class="small-12 large-4 columns first last" valign="middle" align="center">"#
        ),
        "{out}"
    );
}

#[test]
fn an_attribute_a_component_reads_is_not_copied_to_the_output() {
    let out = transform(r#"<card title="News" id="c1">Body</card>"#);
    let table = &out[..out.find('>').unwrap()];
    assert!(table.contains(r#" id="c1""#), "{out}");
    assert!(!table.contains("title="), "{out}");
}

#[test]
fn the_v1_names_of_an_attribute_are_read_and_not_copied() {
    let out = transform(r#"<row><columns small="6" large="4">A</columns></row>"#);
    assert!(
        out.contains(r#"<th class="small-6 large-4 columns first last">"#),
        "{out}"
    );
}

// --- names ---

#[test]
fn a_renamed_image_tag_is_transformed() {
    let mut config = Config::default();
    config.components.image = "photo".into();
    let out = Inky::with_config(config).transform(r#"<photo src="a.jpg" alt="A">"#);
    assert_eq!(out, r#"<img src="a.jpg" alt="A" style="max-width: 100%;">"#);
}

#[test]
fn the_catalog_lists_the_other_name_as_configured() {
    let mut config = Config::default();
    config.components.h_line = "rule".into();
    assert_eq!(in_catalog(&config, "divider").aliases, ["rule", "hr"]);
}

#[test]
fn a_tag_is_not_listed_as_its_own_other_name() {
    let config = Config {
        components: ComponentNames::v1(),
        ..Config::default()
    };
    assert!(in_catalog(&config, "columns").aliases.is_empty());
}

#[test]
fn every_name_the_parser_matches_is_listed_once() {
    // Two components given the same name: the name is still listed once.
    let names = ComponentNames {
        callout: "card".into(),
        ..ComponentNames::default()
    };
    let tags = names.all_tags();
    assert_eq!(tags.iter().filter(|tag| **tag == "card").count(), 1);
}
