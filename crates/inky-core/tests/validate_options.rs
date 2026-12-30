//! Validation that a caller can act on: rules can be turned off, a fragment
//! is not judged as a whole email, and a finding says where it is.

use inky_core::validate::{self, Diagnostic, Severity, ValidateOptions};
use inky_core::Config;

fn run(html: &str, options: &ValidateOptions) -> Vec<Diagnostic> {
    validate::validate_with(html, &Config::default(), options)
}

fn rules(diags: &[Diagnostic]) -> Vec<&str> {
    diags.iter().map(|d| d.rule).collect()
}

fn find<'a>(diags: &'a [Diagnostic], rule: &str) -> Vec<&'a Diagnostic> {
    diags.iter().filter(|d| d.rule == rule).collect()
}

// --- options ---

#[test]
fn a_fragment_is_not_asked_for_whole_email_parts() {
    let html = "<callout>Your order has shipped.</callout>";
    let whole = run(html, &ValidateOptions::default());
    for rule in [
        "missing-container",
        "missing-preheader",
        "spam-missing-unsubscribe",
    ] {
        assert!(rules(&whole).contains(&rule), "expected {rule} by default");
    }

    let fragment = run(
        html,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    assert!(fragment.is_empty(), "{:?}", rules(&fragment));
}

#[test]
fn a_disabled_rule_is_not_reported() {
    let html = r#"<container><row><columns>Hi</columns></row></container>"#;
    let options = ValidateOptions {
        disabled: vec!["v1-syntax".to_string()],
        ..Default::default()
    };
    let diags = run(html, &options);
    assert!(!rules(&diags).contains(&"v1-syntax"));
    assert!(rules(&diags).contains(&"missing-preheader"));
}

#[test]
fn unknown_rule_names_can_be_detected() {
    assert!(validate::rule("missing-alt").is_some());
    assert!(validate::rule("no-such-rule").is_none());
}

// --- preheader ---

#[test]
fn a_preview_tag_counts_as_a_preheader() {
    let html = "<container><preview>Your order shipped</preview><row><column>Hi</column></row></container>";
    let diags = run(html, &ValidateOptions::default());
    assert!(!rules(&diags).contains(&"missing-preheader"));
}

// --- one finding per place, with its position ---

#[test]
fn each_image_without_alt_is_reported_with_its_position() {
    let html = "<container>\n  <img src=\"a.png\" alt=\"A\" width=\"10\">\n  <img src=\"b.png\" width=\"10\">\n    <img src=\"c.png\" width=\"10\">\n</container>";
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "missing-alt");
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].line, found[0].column), (Some(3), Some(3)));
    assert_eq!(
        found[0].element.as_deref(),
        Some(r#"<img src="b.png" width="10">"#)
    );
    assert_eq!((found[1].line, found[1].column), (Some(4), Some(5)));
}

#[test]
fn a_button_without_href_is_reported_with_its_position() {
    let html = "<container>\n<button href=\"https://example.com\">Ok</button>\n<button>Go</button>\n</container>";
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "button-no-href");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!((found[0].line, found[0].column), (Some(3), Some(1)));
    assert_eq!(found[0].element.as_deref(), Some("<button>"));
}

#[test]
fn a_position_after_a_raw_block_is_still_right() {
    let html = "<container>\n<raw>\n<button>Plain</button>\n<img src=\"r.png\" width=\"1\">\n</raw>\n<button>Go</button>\n<img src=\"x.png\" width=\"1\">\n</container>";
    let diags = run(html, &ValidateOptions::default());
    let buttons = find(&diags, "button-no-href");
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].line, Some(6));
    let images = find(&diags, "missing-alt");
    let lines: Vec<_> = images.iter().map(|d| d.line).collect();
    assert_eq!(lines, vec![Some(4), Some(7)]);
}

#[test]
fn each_v1_tag_is_reported_with_its_position_and_fix() {
    let html = "<container>\n<row>\n<columns large=\"6\">A</columns>\n<columns>B</columns>\n</row>\n</container>";
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "v1-syntax");
    let columns: Vec<_> = found
        .iter()
        .filter(|d| d.message.starts_with("<columns>"))
        .collect();
    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0].line, Some(3));
    assert_eq!(columns[1].line, Some(4));
    assert_eq!(
        columns[0].fix.as_deref(),
        Some("Rename the tag to <column>, or run `inky migrate`.")
    );
    let large: Vec<_> = found
        .iter()
        .filter(|d| d.message.starts_with(r#"<columns large="...">"#))
        .collect();
    assert_eq!(large.len(), 1);
    assert_eq!(large[0].line, Some(3));
}

// --- tags that do not exist ---

#[test]
fn a_misspelled_component_is_reported_with_the_nearest_name() {
    let html = "<container>\n<calout>Hi</calout>\n<buton href=\"https://example.com\">Go</buton>\n</container>";
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "unknown-tag");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, Some(2));
    assert!(
        found[0].message.contains("<calout>"),
        "{}",
        found[0].message
    );
    assert_eq!(found[0].fix.as_deref(), Some("Did you mean <callout>?"));
    assert_eq!(found[1].fix.as_deref(), Some("Did you mean <button>?"));
}

#[test]
fn known_tags_are_not_reported_as_unknown() {
    let html = r#"<container><row><column><p>Text <b>bold</b> <font color="red">x</font></p>
<ink-card title="x">Custom</ink-card>
<center><menu><item href="https://example.com">A</item></menu></center>
<raw><whatever>kept</whatever></raw>
<!--[if mso]><v:rect xmlns:v="urn:schemas-microsoft-com:vml"></v:rect><![endif]-->
<image src="a.png" alt="A" width="10">
<columns>old</columns><h-line>
</column></row></container>"#;
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "unknown-tag");
    assert!(
        found.is_empty(),
        "{:?}",
        found.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}

#[test]
fn an_unknown_tag_with_no_near_name_has_no_suggestion() {
    let diags = run(
        "<container><zzzzzzzz>x</zzzzzzzz></container>",
        &ValidateOptions::default(),
    );
    let found = find(&diags, "unknown-tag");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].fix, None);
}

// --- column sizes ---

#[test]
fn a_column_wider_than_the_grid_is_reported() {
    let html = "<container><row>\n<column lg=\"13\">A</column>\n<column sm=\"0\">B</column>\n<column lg=\"6\" sm=\"12\">C</column>\n<columns large=\"x\">D</columns>\n</row></container>";
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "column-size");
    let lines: Vec<_> = found.iter().map(|d| d.line).collect();
    assert_eq!(lines, vec![Some(2), Some(3), Some(5)]);
    assert!(found[0].message.contains("13"), "{}", found[0].message);
    assert!(found[0].message.contains("12"), "{}", found[0].message);
}

// --- the rule list ---

#[test]
fn every_reported_rule_is_in_the_rule_list() {
    // A template that trips as many rules as possible.
    let html = r##"<row><columns large="13"><calout>x</calout>
<button>GO NOW!!!</button><button href="mailto:a@example.com">Mail</button>
<img src="a.png"><img src="b.png" alt="image">
<a href="http://example.com">click here</a><a href="">x</a><a href="#">y</a>
<a href="https://bit.ly/x">short</a>
<video poster="p.jpg"></video><hero>h</hero>
<social><social-link href="https://example.com">s</social-link></social>
<spacer size="16"></spacer><h-line>
<p style="color:#eeeeee;background-color:#ffffff;display:flex">FREE WINNER ACT NOW URGENT!!!!</p>
</columns></row>"##;
    let diags = run(html, &ValidateOptions::default());
    assert!(diags.len() > 10);
    for d in &diags {
        assert!(
            validate::rule(d.rule).is_some(),
            "rule {} is reported but not listed",
            d.rule
        );
    }
}

#[test]
fn the_rule_list_says_which_rules_need_a_whole_email() {
    let whole_email: Vec<_> = validate::rules()
        .iter()
        .filter(|r| r.whole_email)
        .map(|r| r.id)
        .collect();
    assert_eq!(
        whole_email,
        vec![
            "missing-container",
            "missing-lang",
            "missing-preheader",
            "spam-image-heavy",
            "spam-missing-unsubscribe"
        ]
    );
}

#[test]
fn a_preheader_tag_is_known_and_counts_as_a_preheader() {
    let html = "<container><preheader>Your order shipped</preheader><row><column>Hi</column></row></container>";
    let rules: Vec<&str> =
        validate::validate_with(html, &Config::default(), &ValidateOptions::default())
            .iter()
            .map(|d| d.rule)
            .collect();
    assert!(!rules.contains(&"unknown-tag"), "{rules:?}");
    assert!(!rules.contains(&"missing-preheader"), "{rules:?}");
}

// --- Findings from review ---

#[test]
fn a_very_long_tag_name_does_not_stop_validation() {
    let name = "a".repeat(200);
    let html = format!("<p>hi</p><{name}>x</{name}>");
    let diags = run(
        &html,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    assert_eq!(find(&diags, "unknown-tag").len(), 1, "{:?}", rules(&diags));
    let html = format!("<p>hi</p><v:{name}>x</v:{name}>");
    let diags = run(
        &html,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    assert!(
        find(&diags, "unknown-tag").is_empty(),
        "{:?}",
        rules(&diags)
    );
}

#[test]
fn svg_mathml_and_old_html_are_not_unknown_tags() {
    let html = r#"<svg><desc>d</desc><filter id="f"><feGaussianBlur stdDeviation="2"/></filter><pattern></pattern><marker></marker><foreignObject></foreignObject><textPath></textPath><animate/></svg>
<math><mrow><mi>x</mi><mo>+</mo><mn>1</mn><mfrac><mi>a</mi><mi>b</mi></mfrac><msup><mi>x</mi><mn>2</mn></msup></mrow></math>
<blink>x</blink><noframes>x</noframes><xmp>x</xmp><rb>x</rb><rtc>x</rtc><noembed>x</noembed><menuitem>x</menuitem>"#;
    let diags = run(
        html,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    let unknown: Vec<_> = find(&diags, "unknown-tag")
        .iter()
        .map(|d| d.message.clone())
        .collect();
    assert!(unknown.is_empty(), "{unknown:?}");
}

#[test]
fn text_that_is_not_a_tag_is_not_an_unknown_tag() {
    let html = "<p>{% if count<limit %}Few{% endif %}</p><p>John <john@example.com></p><p>{{ a<b }}</p><p><%= a<b %></p>";
    let diags = run(
        html,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    let unknown: Vec<_> = find(&diags, "unknown-tag")
        .iter()
        .map(|d| d.message.clone())
        .collect();
    assert!(unknown.is_empty(), "{unknown:?}");
}

#[test]
fn a_column_size_that_a_template_fills_in_is_not_checked() {
    let html = r#"<row><column lg="{% if w %}8{% else %}4{% endif %}">a</column><column lg="*|N|*">b</column><column lg="${n}">c</column><column lg="<?= $n ?>">d</column><column lg>e</column></row>"#;
    let diags = run(
        html,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    let sizes: Vec<_> = find(&diags, "column-size")
        .iter()
        .map(|d| d.message.clone())
        .collect();
    assert!(sizes.is_empty(), "{sizes:?}");
    let diags = run(
        r#"<row><column lg="abc">a</column></row>"#,
        &ValidateOptions {
            fragment: true,
            ..Default::default()
        },
    );
    assert_eq!(find(&diags, "column-size").len(), 1);
}

// --- a template that a layout completes ---

#[test]
fn a_layout_with_the_container_and_preheader_satisfies_the_whole_email_rules() {
    let template = "<row><column><button>Go</button></column></row>";
    let assembled = "<preheader>Hi</preheader><container><row><column><button>Go</button></column></row></container>";
    let diags = validate::validate_source_assembled(
        template,
        assembled,
        &Config::default(),
        &ValidateOptions::default(),
    );
    assert!(!rules(&diags).contains(&"missing-container"));
    assert!(!rules(&diags).contains(&"missing-preheader"));
    // A finding about one element is still placed in the template.
    let button = find(&diags, "button-no-href");
    assert_eq!(button.len(), 1);
    assert_eq!((button[0].line, button[0].column), (Some(1), Some(14)));
}

#[test]
fn an_assembled_email_without_a_container_is_reported_once() {
    let template = "<row><column>Body</column></row>";
    let assembled = "<html><body><row><column>Body</column></row></body></html>";
    let diags = validate::validate_source_assembled(
        template,
        assembled,
        &Config::default(),
        &ValidateOptions::default(),
    );
    assert_eq!(find(&diags, "missing-container").len(), 1);
    assert_eq!(find(&diags, "missing-preheader").len(), 1);
}

// --- a color attribute that is not a color ---

#[test]
fn a_color_attribute_that_is_not_a_color_is_reported() {
    let html = "<badge color=\"success\">ok</badge>\n<alert color=\"#12\">x</alert>\n<blockquote background=\"very light\">q</blockquote>";
    let diags = run(html, &ValidateOptions::default());
    let found = find(&diags, "invalid-color");
    assert_eq!(found.len(), 3, "{found:?}");
    // The findings come in the order of the component table.
    let badge = found
        .iter()
        .find(|d| d.message.starts_with("<badge"))
        .unwrap();
    assert_eq!(badge.line, Some(1));
    assert_eq!(
        badge.message,
        "<badge color=\"success\"> is not a CSS color — the value is written into the email as it is"
    );
    assert_eq!(
        badge.fix.as_deref(),
        Some("Use a CSS color such as #1a73b5 or rgb(26, 115, 181).")
    );
    let mut lines: Vec<_> = found.iter().map(|d| d.line).collect();
    lines.sort();
    assert_eq!(lines, [Some(1), Some(2), Some(3)]);
}

#[test]
fn every_form_of_a_css_color_is_accepted() {
    let colors = [
        "#fff",
        "#FFFA",
        "#1a73b5",
        "#1a73b580",
        "red",
        "RebeccaPurple",
        "transparent",
        "currentColor",
        "inherit",
        "rgb(26, 115, 181)",
        "rgba(0,0,0,.5)",
        "hsl(210 75% 40%)",
        "oklch(60% 0.15 250)",
        "var(--brand)",
        " #333333 ",
    ];
    for color in colors {
        let html = format!("<badge color=\"{color}\" text-color=\"{color}\">ok</badge>");
        let diags = run(&html, &ValidateOptions::default());
        assert!(find(&diags, "invalid-color").is_empty(), "{color}");
    }
}

#[test]
fn a_color_that_a_template_tag_or_an_empty_value_gives_is_not_checked() {
    for value in [
        "{{ brand }}",
        "<%= color %>",
        "{% if a %}red{% endif %}",
        "",
    ] {
        let html = format!("<badge color=\"{value}\">ok</badge>");
        let diags = run(&html, &ValidateOptions::default());
        assert!(find(&diags, "invalid-color").is_empty(), "{value}");
    }
}

#[test]
fn an_attribute_that_takes_a_name_is_not_a_color_attribute() {
    let html = "<callout color=\"success\">x</callout><button href=\"https://example.com\" color=\"alert\">Go</button>";
    let diags = run(html, &ValidateOptions::default());
    assert!(find(&diags, "invalid-color").is_empty());
}

// --- a page with a layout of its own ---

fn missing_container(html: &str) -> usize {
    let diags =
        validate::validate_source_with(html, &Config::default(), &ValidateOptions::default());
    find(&diags, "missing-container").len()
}

#[test]
fn a_page_with_a_layout_table_of_its_own_needs_no_container() {
    // A host that puts Inky tags into its own page: the table sets the width.
    let html = concat!(
        "<html><body><table width=\"600\" align=\"center\"><tr><td>",
        "<callout>Your order has shipped.</callout>",
        "<button href=\"https://example.com\">Track it</button>",
        "</td></tr></table></body></html>",
    );
    assert_eq!(missing_container(html), 0);
}

#[test]
fn the_page_table_of_an_inky_email_is_not_a_layout_of_its_own() {
    // The starter layout of `inky init`: only a <container> sets the width.
    let html = concat!(
        "<html><body><table class=\"body\"><tr><td class=\"center\" align=\"center\">",
        "<row><column>Hello</column></row>",
        "</td></tr></table></body></html>",
    );
    assert_eq!(missing_container(html), 1);
}

#[test]
fn a_table_inside_a_component_is_not_a_layout_of_its_own() {
    let html = concat!(
        "<html><body><row><column>",
        "<table><tr><td>Item</td><td>$5</td></tr></table>",
        "</column></row></body></html>",
    );
    assert_eq!(missing_container(html), 1);
}

#[test]
fn a_layout_table_inside_the_page_table_counts() {
    let html = concat!(
        "<html><body><table class=\"body\"><tr><td>",
        "<table class=\"wrap\" width=\"600\"><tr><td><callout>Hi</callout></td></tr></table>",
        "</td></tr></table></body></html>",
    );
    assert_eq!(missing_container(html), 0);
}
