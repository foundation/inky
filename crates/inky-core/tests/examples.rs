//! The example emails of `examples/emails`: each one builds with no finding,
//! and the list of them (`examples.json`) says what is there. The site shows
//! these emails next to their source, so a change to Inky that breaks one of
//! them fails here first.
#![cfg(feature = "pipeline")]

use inky_core::build::{BuildOptions, Builder};
use inky_core::validate::validate_spam;
use inky_core::Config;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Gmail leaves out a `<style>` block larger than this.
const GMAIL_STYLE_LIMIT: usize = 16 * 1024;

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/emails")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn manifest() -> Value {
    serde_json::from_str(&read(&project().join("examples.json"))).expect("examples.json")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("`{key}` is missing in {value}"))
}

fn texts(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` is missing in {value}"))
        .iter()
        .map(|v| v.as_str().expect("a text").to_string())
        .collect()
}

/// The tags of the Inky components in one template, in the order of the
/// registry.
fn components_of(source: &str) -> Vec<String> {
    inky_core::catalog::usage(source, &Config::default())
        .into_iter()
        .map(|component| component.tag)
        .collect()
}

/// The text between `open` and `close`, for each place `open` is found.
fn between<'a>(html: &'a str, open: &str, close: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(close) else { break };
        found.push(&after[..end]);
        rest = &after[end..];
    }
    found
}

#[test]
fn every_example_builds_with_no_finding() {
    let project = project();
    let manifest = manifest();
    let base = project.join(text(&manifest, "base"));
    let image_base = text(&manifest, "image_base");
    let images: BTreeSet<String> = manifest["images"]
        .as_array()
        .expect("images")
        .iter()
        .map(|image| text(image, "file").to_string())
        .collect();
    // The site builds with the options of the list, so they are the ones
    // of this test.
    assert_eq!(
        manifest["build"],
        serde_json::json!({ "plain_text": true, "trim_css": true }),
        "the build options of the list"
    );
    let options = BuildOptions {
        plain_text: true,
        trim_css: true,
        ..BuildOptions::default()
    };
    let builder = Builder::new(&options);
    let mut images_used = BTreeSet::new();

    for example in manifest["examples"].as_array().expect("examples") {
        let slug = text(example, "slug");
        let source = read(&project.join(text(example, "template")));
        let data: Value = serde_json::from_str(&read(&project.join(text(example, "data"))))
            .unwrap_or_else(|e| panic!("{slug}: the data is not JSON: {e}"));

        let built = builder
            .build(&source, Some(&base), Some(&data))
            .unwrap_or_else(|e| panic!("{slug}: {e}"));

        let findings: Vec<String> = built
            .diagnostics
            .iter()
            .map(|d| format!("[{}] {}", d.rule, d.message))
            .collect();
        assert!(findings.is_empty(), "{slug}: {findings:#?}");
        assert!(built.warnings.is_empty(), "{slug}: {:#?}", built.warnings);
        let spam: Vec<String> = validate_spam(&built.html)
            .iter()
            .map(|d| format!("[{}] {}", d.rule, d.message))
            .collect();
        assert!(spam.is_empty(), "{slug}: {spam:#?}");

        // The data fills every value, and the subject of the list is the
        // title of the email.
        assert!(!built.html.contains("{{"), "{slug}: a value is not filled");
        assert!(!built.html.contains("{%"), "{slug}: a tag is not run");
        let title = between(&built.html, "<title>", "</title>");
        assert_eq!(title, [text(example, "subject")], "{slug}: the subject");
        assert!(
            built.html.contains(text(example, "preheader")),
            "{slug}: the preheader of the list is not in the email"
        );
        let plain = built.plain_text.as_deref().unwrap_or_default();
        assert!(!plain.trim().is_empty(), "{slug}: no plain text");

        for style in between(&built.html, "<style", "</style>") {
            assert!(
                style.len() < GMAIL_STYLE_LIMIT,
                "{slug}: a style block of {} bytes",
                style.len()
            );
        }

        assert_eq!(
            components_of(&source),
            texts(example, "components"),
            "{slug}: the components of the list are not those of the template"
        );

        // Every picture is one of the list, at the address the site serves.
        for src in between(&built.html, "src=\"", "\"")
            .into_iter()
            .chain(between(&built.html, "url('", "'"))
        {
            let file = src
                .strip_prefix(image_base)
                .unwrap_or_else(|| panic!("{slug}: `{src}` is not under {image_base}"));
            assert!(images.contains(file), "{slug}: `{file}` is not in the list");
            images_used.insert(file.to_string());
        }
    }

    assert_eq!(images_used, images, "a picture of the list is in no email");
}

#[test]
fn the_list_names_every_file_of_the_project() {
    let project = project();
    let manifest = manifest();

    let mut listed = BTreeSet::new();
    for file in texts(&manifest, "shared") {
        assert!(project.join(&file).is_file(), "{file} is not there");
        listed.insert(file);
    }
    for example in manifest["examples"].as_array().expect("examples") {
        for key in ["template", "data"] {
            let file = text(example, key);
            assert!(project.join(file).is_file(), "{file} is not there");
            listed.insert(file.to_string());
        }
    }

    // And the other way: a file in the project that the list leaves out.
    let mut on_disk = BTreeSet::new();
    for folder in [
        "src/emails",
        "src/layouts",
        "src/partials",
        "src/styles",
        "data",
    ] {
        for entry in std::fs::read_dir(project.join(folder)).expect(folder) {
            let name = entry.unwrap().file_name();
            on_disk.insert(format!("{folder}/{}", name.to_string_lossy()));
        }
    }
    assert_eq!(listed, on_disk);
}
