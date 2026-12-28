//! `<preview>` is the inbox preview line. It must be the first thing in the
//! body wherever the author writes it, hold plain text only, and appear once.

use inky_core::Inky;

fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

const DOC: &str = "<html><head><title>T</title></head><body><h1>Title</h1><preview>Seen <b>first</b></preview><p>Body</p></body></html>";

#[test]
fn preview_moves_to_the_start_of_the_body() {
    let output = transform(DOC);
    let body = output.find("<body>").expect("body tag") + "<body>".len();
    assert!(
        output[body..].starts_with("<div class=\"preheader\""),
        "{output}"
    );
    let preheader = output.find("Seen first").expect("preview text");
    let heading = output.find("<h1>").expect("heading");
    assert!(preheader < heading, "{output}");
}

#[test]
fn preview_holds_plain_text_only() {
    let output = transform(DOC);
    assert!(output.contains(">Seen first</div>"), "{output}");
    assert!(!output.contains("<b>first</b>"), "{output}");
}

#[test]
fn only_the_first_preview_is_used() {
    let output = transform("<preview>One</preview><p>Body</p><preview>Two</preview>");
    assert!(output.contains(">One</div>"), "{output}");
    assert!(!output.contains("Two"), "{output}");
    assert_eq!(output.matches("class=\"preheader\"").count(), 1, "{output}");
}

#[test]
fn preview_in_a_fragment_comes_first() {
    let output = transform("<p>Body</p><preview>Hello</preview>");
    assert!(output.starts_with("<div class=\"preheader\""), "{output}");
    assert!(output.ends_with("<p>Body</p>"), "{output}");
}

#[test]
fn preview_is_hidden_in_every_way_clients_honor() {
    let output = transform("<preview>Hello</preview>");
    for declaration in [
        "display: none;",
        "max-height: 0;",
        "max-width: 0;",
        "overflow: hidden;",
        "opacity: 0;",
        "font-size: 1px;",
        "line-height: 1px;",
        "color: transparent;",
        "mso-hide: all;",
    ] {
        assert!(
            output.contains(declaration),
            "missing {declaration}: {output}"
        );
    }
}

#[test]
fn a_short_preview_is_padded_past_the_inbox_preview_length() {
    let output = transform("<preview>Hi</preview>");
    assert!(output.matches("&zwnj;").count() >= 140, "{output}");
    let long = "x".repeat(200);
    let output = transform(&format!("<preview>{long}</preview>"));
    assert!(output.matches("&zwnj;").count() >= 20, "{output}");
}

#[test]
fn preview_keeps_entities_and_template_tags() {
    let output = transform("<preview>Tom &amp; Jerry, hi {{ name }} <%= who %></preview>");
    assert!(
        output.contains(">Tom &amp; Jerry, hi {{ name }} <%= who %></div>"),
        "{output}"
    );
}

#[test]
fn preview_inside_raw_is_left_alone() {
    let output = transform("<raw><preview>Kept</preview></raw>");
    assert_eq!(output, "<preview>Kept</preview>");
}

#[test]
fn an_empty_preview_adds_nothing() {
    assert_eq!(transform("<p>Body</p><preview></preview>"), "<p>Body</p>");
    assert_eq!(transform("<p>Body</p><preview/>"), "<p>Body</p>");
}

#[test]
fn preheader_is_another_name_for_preview() {
    let output = transform("<p>Body</p><preheader>Hello</preheader>");
    assert_eq!(output, transform("<p>Body</p><preview>Hello</preview>"));
    assert!(output.starts_with("<div class=\"preheader\""), "{output}");
    assert!(output.contains(">Hello</div>"), "{output}");
    assert!(!output.contains("<preheader"), "{output}");
}

#[test]
fn the_first_of_either_name_is_used() {
    let output = transform("<preview>One</preview><preheader>Two</preheader>");
    assert!(
        output.contains(">One</div>") && !output.contains("Two"),
        "{output}"
    );
    let output = transform("<preheader>Two</preheader><preview>One</preview>");
    assert!(
        output.contains(">Two</div>") && !output.contains("One"),
        "{output}"
    );
}

// --- Which preheader is used, and where it goes ---

#[test]
fn an_empty_preheader_does_not_hide_a_later_one() {
    let output =
        transform("<body><preheader></preheader><p>x</p><preheader>Real</preheader></body>");
    assert!(output.contains(">Real</div>"), "{output}");
    let output = transform("<body><preheader/><preheader>Real</preheader></body>");
    assert!(output.contains(">Real</div>"), "{output}");
}

#[test]
fn a_preheader_in_a_comment_or_a_script_is_not_used() {
    let output = transform(
        "<body><!-- <preheader>Old</preheader> --><container><preheader>Real</preheader></container></body>",
    );
    assert!(output.contains(">Real</div>"), "{output}");
    assert!(!output.contains(">Old</div>"), "{output}");
    let output = transform(
        "<body><script>var s = \"<preheader>js</preheader>\";</script><preheader>Real</preheader></body>",
    );
    assert!(output.contains(">Real</div>"), "{output}");
    assert!(
        output.contains("var s = \"<preheader>js</preheader>\";"),
        "{output}"
    );
}

#[test]
fn the_preheader_goes_after_the_real_body_tag() {
    let output = transform(
        "<html><head><!-- the <body> tag gets a class --><title>t</title></head><body class=\"b\"><preheader>Hi</preheader><p>x</p></body></html>",
    );
    let body = output.find("<body class=\"b\">").expect("body") + "<body class=\"b\">".len();
    assert!(
        output[body..].starts_with("<div class=\"preheader\""),
        "{output}"
    );

    let output = transform(
        "<html><head></head><!--[if mso]><body class=\"mso\"><![endif]--><!--[if !mso]><!--><body class=\"x\"><!--<![endif]--><preheader>Hi</preheader><p>x</p></body></html>",
    );
    let body = output.find("<body class=\"x\">").expect("body") + "<body class=\"x\">".len();
    let preheader = output.find("<div class=\"preheader\"").expect("preheader");
    assert!(preheader >= body, "{output}");
}

#[test]
fn raw_content_in_a_preheader_is_kept() {
    let output = transform("<preheader>Hi <raw>*|NAME|*</raw>, sale</preheader><p>x</p>");
    assert!(output.contains(">Hi *|NAME|*, sale</div>"), "{output}");
}

#[test]
fn a_template_expression_in_a_preheader_is_kept() {
    let output = transform("<preheader>{{ a > b }}</preheader><p>x</p>");
    assert!(output.contains(">{{ a > b }}</div>"), "{output}");
}

#[test]
fn the_text_version_has_the_preheader_without_its_padding() {
    let html =
        transform("<body><preheader>Your order has shipped today</preheader><p>Hello</p></body>");
    let text = inky_core::plaintext::html_to_plain_text(&html);
    assert_eq!(
        text.trim(),
        "Your order has shipped today\n\nHello",
        "{text:?}"
    );
}
