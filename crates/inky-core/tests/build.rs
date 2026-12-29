//! One build of one template: the pipeline, validation, the plain text
//! version and the components used. `inky build` and the C library build
//! through the same `Builder`, from the same `BuildOptions`.
#![cfg(feature = "pipeline")]

use inky_core::build::{BuildOptions, Builder};
use inky_core::pipeline::FrameworkCss;
use inky_core::OutputMode;

fn plain() -> BuildOptions {
    BuildOptions {
        inline_css: false,
        framework_css: FrameworkCss::None,
        ..BuildOptions::default()
    }
}

#[test]
fn a_build_gives_the_html_and_the_findings() {
    // A button with no href is a finding of the source rules.
    let built = Builder::new(&plain())
        .build("<button>Go</button>", None, None)
        .unwrap();
    assert!(built.html.contains(r#"class="button""#), "{}", built.html);
    let rules: Vec<&str> = built.diagnostics.iter().map(|d| d.rule).collect();
    assert!(rules.contains(&"button-no-href"), "{rules:?}");
    assert!(built.plain_text.is_none());
}

#[test]
fn a_build_without_validation_has_no_findings() {
    let built = Builder::new(&plain())
        .without_validation()
        .build("<button>Go</button>", None, None)
        .unwrap();
    assert!(built.html.contains(r#"class="button""#));
    assert!(built.diagnostics.is_empty());
}

#[test]
fn the_plain_text_version_is_made_when_asked_for() {
    let options = BuildOptions {
        plain_text: true,
        ..plain()
    };
    let built = Builder::new(&options)
        .build("<p>Hello world</p>", None, None)
        .unwrap();
    assert!(built
        .plain_text
        .expect("no plain text")
        .contains("Hello world"));
}

#[test]
fn a_rule_that_is_turned_off_gives_no_finding() {
    let options = BuildOptions {
        disabled_rules: vec!["button-no-href".to_string()],
        ..plain()
    };
    let built = Builder::new(&options)
        .build("<button>Go</button>", None, None)
        .unwrap();
    assert!(built.diagnostics.iter().all(|d| d.rule != "button-no-href"));
}

#[test]
fn the_grid_and_the_output_mode_come_from_the_options() {
    let options = BuildOptions {
        columns: 16,
        output_mode: OutputMode::Hybrid,
        ..plain()
    };
    let built = Builder::new(&options)
        .build(
            "<row><column>A</column><column>B</column></row>",
            None,
            None,
        )
        .unwrap();
    assert!(built.html.contains("small-16 large-8"), "{}", built.html);
    assert!(built.html.contains("<!--[if mso]>"), "{}", built.html);
}

#[test]
fn the_components_a_template_uses_are_counted() {
    let built = Builder::new(&plain())
        .build("<callout>A</callout><callout>B</callout>", None, None)
        .unwrap();
    assert_eq!(built.components.len(), 1);
    assert_eq!(built.components[0].tag, "callout");
    assert_eq!(built.components[0].count, 2);
}
