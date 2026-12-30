//! Which components a template uses: a tool shows it to the author, and it
//! is how a plain HTML tag that Inky took over gets noticed.

use inky_core::catalog::{self, ComponentUse};
use inky_core::{migrate, Config};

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

#[test]
fn migrate_notes_a_plain_tag_that_v2_takes_over() {
    let result = migrate::migrate(
        "<row><columns><blockquote>Q</blockquote><blockquote>R</blockquote></columns></row>",
    );
    assert_eq!(result.notes.len(), 1, "{:?}", result.notes);
    let note = &result.notes[0];
    assert!(note.contains("<blockquote>"), "{note}");
    assert!(note.contains("2"), "{note}");
    assert!(note.contains("<raw>"), "{note}");
    assert!(
        result.html.contains("<blockquote>Q</blockquote>"),
        "migrate must not rewrite it"
    );
}

#[test]
fn migrate_notes_a_video_too() {
    let result = migrate::migrate(r#"<video src="a.mp4" controls></video>"#);
    assert_eq!(result.notes.len(), 1, "{:?}", result.notes);
    assert!(result.notes[0].contains("<video>"));
}

#[test]
fn migrate_has_no_note_for_tags_that_v1_already_took_over() {
    let result = migrate::migrate(
        r#"<center><menu><item href="/">Home</item></menu></center><button href="/">Go</button><raw><blockquote>Plain</blockquote></raw>"#,
    );
    assert!(result.notes.is_empty(), "{:?}", result.notes);
}

#[test]
fn migrate_takes_the_corner_classes_off_a_button_and_names_the_variable() {
    // v1 gave one button round corners with a class. Every button now takes
    // its corners from one variable of the theme.
    let result = migrate::migrate(
        r##"<button class="radius large" href="#">A</button><button class="rounded" href="#">B</button>"##,
    );
    assert_eq!(
        result.html,
        r##"<button size="large" href="#">A</button><button href="#">B</button>"##
    );
    assert_eq!(result.notes.len(), 1, "{:?}", result.notes);
    let note = &result.notes[0];
    assert!(note.contains("$button-radius"), "{note}");
    assert!(note.contains("2 buttons"), "{note}");
}

#[test]
fn migrate_has_no_note_for_a_button_without_a_corner_class() {
    let result = migrate::migrate(r##"<button class="large" href="#">A</button>"##);
    assert!(result.notes.is_empty(), "{:?}", result.notes);
}
