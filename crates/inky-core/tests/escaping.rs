//! Attribute values are decoded by the HTML parser. A component must encode
//! them again when it writes them back, or a value can add markup, attributes
//! or CSS declarations to the output.

use inky_core::Inky;
use scraper::{Html, Selector};

/// Every component tag, with the attributes it reads.
const COMPONENTS: &[(&str, &[&str])] = &[
    ("container", &[]),
    ("row", &[]),
    (
        "column",
        &[
            "sm",
            "lg",
            "small",
            "large",
            "no-expander",
            "background",
            "bg-color",
            "bg-width",
        ],
    ),
    (
        "button",
        &[
            "href",
            "target",
            "size",
            "color",
            "width",
            "height",
            "radius",
            "bg-color",
            "text-color",
        ],
    ),
    ("menu", &["direction", "align"]),
    ("item", &["href", "target"]),
    ("callout", &["color"]),
    (
        "spacer",
        &["height", "size", "sm", "lg", "size-sm", "size-lg"],
    ),
    ("wrapper", &["background", "bg-color"]),
    ("divider", &[]),
    ("h-line", &[]),
    ("block-grid", &["up"]),
    ("video", &["src", "poster", "href", "width", "alt"]),
    ("hero", &["background", "bg-color", "width", "height"]),
    ("social", &["align"]),
    ("social-link", &["href", "platform", "icon", "color"]),
    ("accordion", &[]),
    ("accordion-item", &["title"]),
    ("card", &["image", "title", "href"]),
    ("alert", &["type", "color"]),
    ("badge", &["color", "text-color"]),
    ("code-box", &["align", "color", "size", "spacing"]),
    ("page", &[]),
    ("data-table", &["spacing"]),
    ("blockquote", &["cite", "color"]),
];

fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

/// Encode a value for use inside a double-quoted attribute in the source.
fn source_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Build `<tag a="payload" b="payload" class="payload" data-x="payload">Text</tag>`.
fn component_with(tag: &str, attrs: &[&str], payload: &str) -> String {
    let value = source_attr(payload);
    let mut html = format!("<{tag}");
    for name in attrs.iter().chain(["class", "data-x"].iter()) {
        html.push_str(&format!(r#" {name}="{value}""#));
    }
    html.push_str(&format!(">Text</{tag}>"));
    html
}

#[test]
fn a_quote_in_an_attribute_value_adds_no_attribute() {
    let payload = r#"x" onmouseover="alert(1)"#;
    for (tag, attrs) in COMPONENTS {
        let output = transform(&component_with(tag, attrs, payload));
        let doc = Html::parse_fragment(&output);
        let all = Selector::parse("*").unwrap();
        for el in doc.select(&all) {
            assert!(
                el.value().attr("onmouseover").is_none(),
                "<{tag}> let a value add an attribute:\n{output}"
            );
        }
    }
}

#[test]
fn a_space_in_an_attribute_value_adds_no_attribute() {
    let payload = "x onmouseover=alert(1)";
    for (tag, attrs) in COMPONENTS {
        let output = transform(&component_with(tag, attrs, payload));
        let doc = Html::parse_fragment(&output);
        let all = Selector::parse("*").unwrap();
        for el in doc.select(&all) {
            assert!(
                el.value().attr("onmouseover").is_none(),
                "<{tag}> let a value add an attribute:\n{output}"
            );
        }
    }
}

#[test]
fn markup_in_an_attribute_value_adds_no_element() {
    let payload = "<s>x</s>";
    let s = Selector::parse("s").unwrap();
    for (tag, attrs) in COMPONENTS {
        let output = transform(&component_with(tag, attrs, payload));
        let doc = Html::parse_fragment(&output);
        assert!(
            doc.select(&s).next().is_none(),
            "<{tag}> let a value add an element:\n{output}"
        );
    }
}

#[test]
fn a_semicolon_in_an_attribute_value_adds_no_css_declaration() {
    let payload = "red; background: url(https://example.com/x.png)";
    for (tag, attrs) in COMPONENTS {
        // A hero background is a URL: it belongs in the style, and has its own test.
        let attrs: Vec<&str> = attrs
            .iter()
            .copied()
            .filter(|name| *name != "background")
            .collect();
        let output = transform(&component_with(tag, &attrs, payload));
        let doc = Html::parse_fragment(&output);
        let styled = Selector::parse("[style]").unwrap();
        for el in doc.select(&styled) {
            let style = el.value().attr("style").unwrap();
            assert!(
                !style.contains("example.com"),
                "<{tag}> let a value add a CSS declaration:\n{output}"
            );
        }
    }
}

#[test]
fn a_quote_in_a_hero_background_stays_inside_the_url() {
    let output = transform(
        r#"<hero background="a.png'); background: url('https://example.com/x.png">Text</hero>"#,
    );
    let doc = Html::parse_fragment(&output);
    let table = Selector::parse("table.hero").unwrap();
    let style = doc
        .select(&table)
        .next()
        .unwrap()
        .value()
        .attr("style")
        .unwrap();
    // The address is written twice: in the shorthand and in
    // `background-image`.
    assert_eq!(style.matches("url(").count(), 2, "{style}");
    assert_eq!(style.matches('\'').count(), 4, "{style}");
}

#[test]
fn blockquote_cite_is_written_as_text() {
    let output =
        transform(r#"<blockquote cite="&lt;b&gt;Sam&lt;/b&gt; &amp; Co">Hello</blockquote>"#);
    assert!(
        output.contains("&lt;b&gt;Sam&lt;/b&gt; &amp; Co"),
        "{output}"
    );
}

#[test]
fn card_title_is_written_as_text() {
    let output = transform(r#"<card title="&lt;i&gt;Hi&lt;/i&gt; &amp; you">Body</card>"#);
    assert!(
        output.contains("&lt;i&gt;Hi&lt;/i&gt; &amp; you"),
        "{output}"
    );
}

#[test]
fn button_href_keeps_its_encoded_ampersand() {
    let output = transform(r#"<button href="?a=1&amp;b=2">Go</button>"#);
    assert!(output.contains(r#"href="?a=1&amp;b=2""#), "{output}");
}

#[test]
fn passthrough_attribute_keeps_its_encoded_quote() {
    let output = transform(r#"<callout data-note="say &quot;hi&quot;">Text</callout>"#);
    assert!(
        output.contains(r#"data-note="say &quot;hi&quot;""#),
        "{output}"
    );
}

#[test]
fn a_plain_target_is_still_written_without_quotes() {
    let output = transform(r#"<button href="https://example.com" target="_blank">Go</button>"#);
    assert!(output.contains(" target=_blank"), "{output}");
}

#[test]
fn a_template_tag_in_an_attribute_is_left_alone() {
    let output = transform(r#"<button href="{{ url }}">Go</button>"#);
    assert!(output.contains(r#"href="{{ url }}""#), "{output}");
}

// --- Template expressions and raw content inside attributes ---

#[test]
fn a_template_expression_in_a_style_value_is_kept() {
    let output = transform(r#"<alert color="{{ c }}">x</alert>"#);
    assert!(output.contains("background-color: {{ c }};"), "{output}");
    let output = transform(r#"<spacer height="{{ h }}"></spacer>"#);
    assert!(output.contains(r#"height="{{ h }}""#), "{output}");
    assert!(output.contains("font-size:{{ h }}px"), "{output}");
}

#[test]
fn a_template_expression_is_written_back_as_it_was() {
    let output = transform(
        r#"<button href='{{ route("home") }}' class='{{ a > b ? "x" : "y" }}'>Go</button>"#,
    );
    assert!(output.contains(r#"{{ route("home") }}"#), "{output}");
    assert!(output.contains(r#"{{ a > b ? "x" : "y" }}"#), "{output}");
    let output = transform(r#"<card title='{{ t|default("Hi") }}'>x</card>"#);
    assert!(output.contains(r#"{{ t|default("Hi") }}"#), "{output}");
    let output = transform("<p>{{ a < b }} and {{ c > d }}</p>");
    assert!(output.contains("{{ a < b }} and {{ c > d }}"), "{output}");
}

#[test]
fn an_encoded_value_inside_a_template_expression_stays_encoded() {
    // What comes in encoded goes out encoded: the output is never less
    // safe than the source.
    let output =
        transform(r#"<button href="{{ x&quot; onmouseover=&quot;alert(1) }}">Go</button>"#);
    assert!(!output.contains(r#"onmouseover="alert"#), "{output}");
    assert!(output.contains("&quot; onmouseover=&quot;"), "{output}");
}

#[test]
fn raw_content_in_a_component_attribute_is_restored() {
    let output = transform(r#"<button href="<raw>{{ url("x") }}</raw>">Go</button>"#);
    assert!(output.contains(r#"href="{{ url("x") }}""#), "{output}");
    assert!(!output.contains("###raw"), "{output}");
    let output = transform(r#"<row class="<raw><%= c %></raw>"><column>x</column></row>"#);
    assert!(output.contains(r#"class="row <%= c %>""#), "{output}");
    let output = transform(r#"<spacer height="<raw>[[h]]</raw>"></spacer>"#);
    assert!(output.contains(r#"height="[[h]]""#), "{output}");
    assert!(!output.contains("###raw"), "{output}");
}

#[test]
fn a_css_value_is_cut_before_it_is_encoded() {
    let output =
        transform(r#"<social-link platform="x" href="https://x.com" color="a>b">X</social-link>"#);
    assert!(!output.contains("a&gt text"), "{output}");
    assert!(
        !output.contains("&gt; text-decoration") || output.contains("a&gt;b;"),
        "{output}"
    );
    assert!(output.contains("text-decoration: none"), "{output}");
}

#[test]
fn an_image_tag_encodes_its_values() {
    let output = transform("<image src='a\" onmouseover=\"x' alt='b\" onclick=\"y'>");
    let doc = Html::parse_fragment(&output);
    let img = doc
        .select(&Selector::parse("img").unwrap())
        .next()
        .unwrap_or_else(|| panic!("{output}"));
    assert!(img.value().attr("onmouseover").is_none(), "{output}");
    assert!(img.value().attr("onclick").is_none(), "{output}");
    assert_eq!(img.value().attr("src"), Some("a\" onmouseover=\"x"));

    let output = transform("<image src='\"><script>alert(1)</script>'>");
    let doc = Html::parse_fragment(&output);
    assert!(
        doc.select(&Selector::parse("script").unwrap())
            .next()
            .is_none(),
        "{output}"
    );

    let output = transform(r#"<image src="a.png" width="red;background:url(http://evil/x)">"#);
    assert!(!output.contains("background:url"), "{output}");
    let output = transform(r#"<image src="a.png" width="1&#59;background:red">"#);
    assert!(!output.contains("background:"), "{output}");
    assert!(!output.contains("&#59;"), "{output}");
    let output = transform(r#"<image src="a.png" class='a" onload="x'>"#);
    let doc = Html::parse_fragment(&output);
    let img = doc.select(&Selector::parse("img").unwrap()).next().unwrap();
    assert!(img.value().attr("onload").is_none(), "{output}");
}

#[test]
fn an_ordinary_image_tag_is_unchanged() {
    assert_eq!(
        transform(r#"<image src="a.png" alt="A &amp; B" width="200" class="hero">"#),
        r#"<img src="a.png" alt="A &amp; B" width="200" style="width: 200px; max-width: 100%;" class="hero">"#
    );
    assert_eq!(
        transform(r#"<image src="{{ url }}" alt="x" width="{{ w }}" />"#),
        r#"<img src="{{ url }}" alt="x" width="{{ w }}" style="width: {{ w }}px; max-width: 100%;">"#
    );
}

// --- Text that looks like one of the library's own placeholders ---

#[test]
fn text_that_looks_like_a_merge_placeholder_is_not_replaced() {
    let output = transform("<p>literal ###merge0### here {{ name }}</p>");
    assert!(
        output.contains("<p>literal ###merge0### here {{ name }}</p>"),
        "{output}"
    );
    let output = transform("<p>{{ a }} ###merge1### {{ b }} ###merge0###</p>");
    assert!(
        output.contains("<p>{{ a }} ###merge1### {{ b }} ###merge0###</p>"),
        "{output}"
    );
}

#[test]
fn text_that_looks_like_a_raw_placeholder_is_not_replaced() {
    let output = transform("<p><!--###raw0###--> and ###raw0###</p><raw><b>kept</b></raw>");
    assert!(
        output.contains("<!--###raw0###--> and ###raw0###"),
        "{output}"
    );
    assert!(output.contains("<b>kept</b>"), "{output}");
}

#[test]
fn text_that_looks_like_a_cell_placeholder_is_not_made_a_cell() {
    let output =
        transform("<p>###bgtd###x###/bgtd###</p><block-grid up=\"2\"><td>one</td></block-grid>");
    assert!(output.contains("<p>###bgtd###x###/bgtd###</p>"), "{output}");
    assert!(output.contains("<td>one</td>"), "{output}");
}

#[test]
fn a_preview_keeps_raw_content_when_the_source_has_placeholder_text() {
    let output = transform(
        "<preview>Hi <raw>{name}</raw> ###raw0###</preview><p><!--###raw0###--> ###merge0### {{ x }}</p>",
    );
    assert!(output.contains("Hi {name} ###raw0###</div>"), "{output}");
    assert!(
        output.contains("<p><!--###raw0###--> ###merge0### {{ x }}</p>"),
        "{output}"
    );
}

// --- A self-closing component with `/>` or `>` in an attribute value ---

#[test]
fn a_self_closing_component_may_hold_a_slash_and_bracket_in_a_value() {
    let output = transform(r#"<spacer height="5" data-x="a/>b"/><p>end</p>"#);
    assert!(output.contains(r#"data-x="a/&gt;b""#), "{output}");
    assert!(output.contains("<p>end</p>"), "{output}");
}

#[test]
fn a_stray_quote_in_a_self_closing_component_does_not_reach_the_next_tag() {
    let output = transform(r#"<spacer height=5" /><p class="x">one</p><divider />"#);
    assert!(output.contains(r#"<p class="x">one</p>"#), "{output}");
    assert!(output.contains(r#"class="divider""#), "{output}");
}

#[test]
fn a_self_closing_component_may_hold_a_bracket_in_a_value() {
    let output = transform(r#"<spacer height="5" title="a>b"/><p>end</p>"#);
    assert!(output.contains(r#"title="a&gt;b""#), "{output}");
    assert!(output.contains("<p>end</p>"), "{output}");
    let output = transform("<divider title='a>b' /><p>end</p>");
    assert!(output.contains("<p>end</p>"), "{output}");
}
