//! Background images: `<hero>` and `<wrapper background="...">`.
//!
//! Every mail client but Outlook for Windows shows a CSS background image.
//! Outlook for Windows gets the same image as VML.

use inky_core::config::{Config, OutputMode};
use inky_core::Inky;
use scraper::{Html, Selector};

fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

fn hybrid(html: &str) -> String {
    Inky::with_config(Config {
        output_mode: OutputMode::Hybrid,
        ..Config::default()
    })
    .transform(html)
}

/// The `style` of the first element that matches `selector`.
fn style_of(output: &str, selector: &str) -> String {
    let doc = Html::parse_fragment(output);
    let selector = Selector::parse(selector).unwrap();
    doc.select(&selector)
        .next()
        .unwrap_or_else(|| panic!("nothing matches in:\n{output}"))
        .value()
        .attr("style")
        .unwrap_or_else(|| panic!("no style in:\n{output}"))
        .to_string()
}

/// The declarations of a style, in order.
fn declarations(style: &str) -> Vec<(String, String)> {
    style
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect()
}

fn position(declarations: &[(String, String)], name: &str) -> usize {
    declarations
        .iter()
        .position(|(property, _)| property == name)
        .unwrap_or_else(|| panic!("no {name} in {declarations:?}"))
}

/// What both components promise about the CSS of a background image.
fn assert_image_css(style: &str, url: &str) {
    let found = declarations(style);
    let value = |name: &str| found[position(&found, name)].1.clone();

    // The Gmail apps do not read `background-size` for an account that is
    // not Google's, but they read the size in the shorthand.
    assert!(
        value("background").contains(&format!("url('{url}') center center / cover no-repeat")),
        "{style}"
    );
    // Yahoo and AOL do not read the size in the shorthand, so the long
    // properties come after it and win there.
    assert_eq!(value("background-image"), format!("url('{url}')"));
    assert_eq!(value("background-size"), "cover");
    assert_eq!(value("background-position"), "center center");
    assert_eq!(value("background-repeat"), "no-repeat");
    for long in [
        "background-image",
        "background-size",
        "background-position",
        "background-repeat",
    ] {
        assert!(
            position(&found, "background") < position(&found, long),
            "{long} must come after the shorthand: {style}"
        );
    }
}

// --- hero ---

#[test]
fn a_hero_writes_its_image_as_the_shorthand_and_as_long_properties() {
    let output = transform(r#"<hero background="https://example.com/a.jpg">Hi</hero>"#);
    assert_image_css(
        &style_of(&output, "table.hero"),
        "https://example.com/a.jpg",
    );
}

#[test]
fn a_hero_can_have_a_color_for_when_its_image_is_not_shown() {
    let output =
        transform(r##"<hero background="https://example.com/a.jpg" bg-color="#123456">Hi</hero>"##);
    let style = style_of(&output, "table.hero");
    assert!(
        style.contains("background: #123456 url('https://example.com/a.jpg')"),
        "{style}"
    );
    assert!(style.contains("background-color: #123456;"), "{style}");
    assert!(output.contains(r##"bgcolor="#123456""##), "{output}");
    // Outlook for Windows shows the color until the image is loaded.
    assert!(
        output.contains(
            r##"<v:fill type="frame" src="https://example.com/a.jpg" color="#123456" />"##
        ),
        "{output}"
    );
}

#[test]
fn a_hero_without_a_color_writes_none() {
    let output = transform(r#"<hero background="https://example.com/a.jpg">Hi</hero>"#);
    assert!(!output.contains("bgcolor"), "{output}");
    assert!(!output.contains("background-color"), "{output}");
    assert!(
        output.contains(r#"<v:fill type="frame" src="https://example.com/a.jpg" />"#),
        "{output}"
    );
}

// --- wrapper ---

#[test]
fn a_wrapper_without_a_background_is_as_before() {
    assert_eq!(
        transform("<wrapper>content</wrapper>"),
        r#"<table role="presentation" cellpadding="0" cellspacing="0" class="wrapper" align="center"><tbody><tr><td class="wrapper-inner">content</td></tr></tbody></table>"#
    );
}

#[test]
fn a_wrapper_can_have_a_background_image() {
    let output = transform(r#"<wrapper background="https://example.com/a.jpg">content</wrapper>"#);
    assert_image_css(
        &style_of(&output, "td.wrapper-inner"),
        "https://example.com/a.jpg",
    );
    // Old clients read the attribute.
    assert!(
        output.contains(r#"<td class="wrapper-inner" background="https://example.com/a.jpg" valign="top" style=""#),
        "{output}"
    );
    // The address is not copied to the table as an attribute of its own.
    assert!(
        !output.contains(r#"class="wrapper" background"#),
        "{output}"
    );
    assert!(
        output.starts_with(r#"<table role="presentation" cellpadding="0" cellspacing="0" class="wrapper" align="center">"#),
        "{output}"
    );
}

#[test]
fn outlook_gets_the_image_of_a_wrapper_as_vml_over_the_whole_width() {
    let output = transform(r#"<wrapper background="https://example.com/a.jpg">content</wrapper>"#);
    let open = concat!(
        "<!--[if mso]>\n",
        r#"<v:rect xmlns:v="urn:schemas-microsoft-com:vml" fill="true" stroke="false" style="mso-width-percent:1000;">"#,
        "\n",
        r#"<v:fill type="frame" src="https://example.com/a.jpg" />"#,
        "\n",
        r#"<v:textbox style="mso-fit-shape-to-text:true" inset="0,0,0,0">"#,
        "\n<![endif]-->\n<div>content</div>\n<!--[if mso]>\n</v:textbox>\n</v:rect>\n<![endif]-->",
    );
    assert!(output.contains(open), "{output}");
    // The VML is inside the cell that has the image.
    let cell = output.find(r#"<td class="wrapper-inner""#).unwrap();
    assert!(cell < output.find("<v:rect").unwrap());
    assert!(output.find("</v:rect>").unwrap() < output.find("</td>").unwrap());
}

#[test]
fn a_wrapper_can_have_a_color_alone() {
    let output = transform(r##"<wrapper bg-color="#123456">content</wrapper>"##);
    assert_eq!(
        output,
        r##"<table role="presentation" cellpadding="0" cellspacing="0" class="wrapper" align="center"><tbody><tr><td class="wrapper-inner" bgcolor="#123456" style="background-color: #123456;">content</td></tr></tbody></table>"##
    );
}

#[test]
fn the_color_of_a_wrapper_shows_where_its_image_does_not() {
    let output = transform(
        r##"<wrapper background="https://example.com/a.jpg" bg-color="#123456">content</wrapper>"##,
    );
    let style = style_of(&output, "td.wrapper-inner");
    assert!(
        style.starts_with("background: #123456 url('https://example.com/a.jpg')"),
        "{style}"
    );
    assert!(style.contains("background-color: #123456;"), "{style}");
    assert!(output.contains(r##"bgcolor="#123456""##), "{output}");
    assert!(
        output.contains(
            r##"<v:fill type="frame" src="https://example.com/a.jpg" color="#123456" />"##
        ),
        "{output}"
    );
}

#[test]
fn a_quote_in_the_background_of_a_wrapper_stays_inside_the_url() {
    let output = transform(
        r#"<wrapper background="a.png'); color: red; background: url('https://example.com/x.png">Text</wrapper>"#,
    );
    let style = style_of(&output, "td.wrapper-inner");
    // The shorthand and `background-image`, and nothing the value added:
    // no third `url(`, and no quote that closes one early.
    assert_eq!(style.matches("url(").count(), 2, "{style}");
    assert_eq!(style.matches('\'').count(), 4, "{style}");
}

#[test]
fn a_color_of_a_wrapper_cannot_add_a_declaration() {
    let output = transform(r#"<wrapper bg-color="red; color: blue">Text</wrapper>"#);
    let style = style_of(&output, "td.wrapper-inner");
    assert_eq!(style, "background-color: red;");
}

#[test]
fn a_hybrid_wrapper_has_its_image_on_the_div_and_as_vml_for_outlook() {
    let output = hybrid(
        r##"<wrapper background="https://example.com/a.jpg" bg-color="#123456">content</wrapper>"##,
    );
    assert_image_css(
        &style_of(&output, "div.wrapper"),
        "https://example.com/a.jpg",
    );
    assert!(
        style_of(&output, "div.wrapper").contains("width:100%;"),
        "{output}"
    );
    // Outlook reads the table in the comment: its cell has the color and
    // the VML.
    assert!(
        output.contains(concat!(
            r##"<td class="wrapper-inner" bgcolor="#123456">"##,
            "\n",
            r#"<v:rect xmlns:v="urn:schemas-microsoft-com:vml" fill="true" stroke="false" style="mso-width-percent:1000;">"#,
        )),
        "{output}"
    );
    assert!(
        output.contains("</v:textbox>\n</v:rect>\n</td></tr></table><![endif]-->"),
        "{output}"
    );
}

#[test]
fn a_hybrid_wrapper_without_a_background_is_as_before() {
    assert_eq!(
        hybrid("<wrapper>content</wrapper>"),
        r#"<!--[if mso]><table role="presentation" cellpadding="0" cellspacing="0" align="center" class="wrapper"><tr><td class="wrapper-inner"><![endif]--><div class="wrapper" style="width:100%;">content</div><!--[if mso]></td></tr></table><![endif]-->"#
    );
}

// --- column ---

const COLUMN_VML_OPEN: &str = concat!(
    "<!--[if mso]>\n",
    r#"<v:rect xmlns:v="urn:schemas-microsoft-com:vml" fill="true" stroke="false" style="width:274px;">"#,
    "\n",
    r#"<v:fill type="frame" src="https://example.com/a.jpg" />"#,
    "\n",
    r#"<v:textbox style="mso-fit-shape-to-text:true" inset="0,0,0,0">"#,
    "\n<![endif]-->\n<div>",
);

#[test]
fn a_column_without_a_background_is_as_before() {
    assert_eq!(
        transform("<row><column>content</column></row>"),
        concat!(
            r#"<table role="presentation" cellpadding="0" cellspacing="0" class="row"><tbody><tr>"#,
            r#"<th class="small-12 large-12 columns first last"><table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><th>content</th>"#,
            "\n",
            r#"<th class="expander" aria-hidden="true"></th></tr></tbody></table></th>"#,
            "</tr></tbody></table>"
        )
    );
}

#[test]
fn a_column_has_its_image_on_the_cell_of_its_content() {
    // The outer cell has the gutters as padding: an image there would
    // run under the gutters.
    let output = transform(
        r#"<row><column lg="6" background="https://example.com/a.jpg">A</column><column lg="6">B</column></row>"#,
    );
    assert_image_css(
        &style_of(&output, "th.columns.first > table th"),
        "https://example.com/a.jpg",
    );
    assert!(
        output.contains(
            r#"<th class="small-12 large-6 columns first"><table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><th background="https://example.com/a.jpg" valign="top" style=""#
        ),
        "{output}"
    );
    // The other column has none.
    assert!(
        output.contains(r#"columns last"><table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><th>B</th>"#),
        "{output}"
    );
}

#[test]
fn a_column_without_a_width_for_its_image_gives_outlook_the_color() {
    // The VML needs a width in pixels, and only the stylesheet knows the
    // widths of the grid.
    let output = transform(
        r##"<row><column background="https://example.com/a.jpg" bg-color="#123456">A</column></row>"##,
    );
    assert!(!output.contains("v:rect"), "{output}");
    assert!(output.contains(r##"bgcolor="#123456""##), "{output}");
}

#[test]
fn a_column_with_a_width_for_its_image_gives_outlook_the_image() {
    let output = transform(
        r#"<row><column lg="6" background="https://example.com/a.jpg" bg-width="274">A</column><column lg="6">B</column></row>"#,
    );
    assert!(
        output.contains(&format!(
            "{COLUMN_VML_OPEN}A</div>\n<!--[if mso]>\n</v:textbox>\n</v:rect>\n<![endif]-->\n</th>"
        )),
        "{output}"
    );
    // The attribute is read, not copied.
    assert!(!output.contains("bg-width"), "{output}");
}

#[test]
fn a_width_that_is_not_a_number_of_pixels_writes_no_vml() {
    for width in ["50%", "wide", "0", "274px;height:1px", ""] {
        let output = transform(&format!(
            r#"<row><column background="https://example.com/a.jpg" bg-width="{width}">A</column></row>"#
        ));
        assert!(!output.contains("v:rect"), "bg-width={width:?}:\n{output}");
        assert!(
            !output.contains("bg-width"),
            "bg-width={width:?}:\n{output}"
        );
    }
}

#[test]
fn a_column_can_have_a_color_alone() {
    let output = transform(r##"<row><column bg-color="#123456">A</column></row>"##);
    assert!(
        output.contains(
            r##"<tbody><tr><th bgcolor="#123456" style="background-color: #123456;">A</th>"##
        ),
        "{output}"
    );
}

#[test]
fn a_hybrid_column_has_its_image_on_the_div_and_as_vml_for_outlook() {
    let output = hybrid(
        r##"<row><column lg="6" background="https://example.com/a.jpg" bg-color="#123456" bg-width="274">A</column><column lg="6">B</column></row>"##,
    );
    let style = style_of(&output, "div.columns");
    assert_image_css(&style, "https://example.com/a.jpg");
    assert!(
        style.starts_with("display:inline-block;width:100%;max-width:50%;vertical-align:top;"),
        "{style}"
    );
    assert!(
        output.contains(concat!(
            r##"<!--[if mso]><td width="50%" valign="top" bgcolor="#123456">"##,
            "\n",
            r#"<v:rect xmlns:v="urn:schemas-microsoft-com:vml" fill="true" stroke="false" style="width:274px;">"#,
        )),
        "{output}"
    );
    assert!(
        output.contains("</v:textbox>\n</v:rect>\n</td><![endif]-->"),
        "{output}"
    );
    // The other column is as before.
    assert!(
        output.contains(r#"<!--[if mso]><td width="50%" valign="top"><![endif]--><div class="small-12 large-6 columns last" style="display:inline-block;width:100%;max-width:50%;vertical-align:top;">B</div><!--[if mso]></td><![endif]-->"#),
        "{output}"
    );
}
