//! The stylesheet side of the components: the look of blockquote, alert,
//! card and badge, theme variables, the components-only stylesheet and the
//! fragment build.
#![cfg(feature = "pipeline")]

use inky_core::pipeline::{FrameworkCss, Pipeline, PipelineOptions};
use inky_core::{scss, Config};

fn css(mode: FrameworkCss, variables: &[(&str, &str)]) -> Result<String, String> {
    let variables: Vec<(String, String)> = variables
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    scss::compile_css("", mode, &variables).map_err(|e| e.to_string())
}

fn build(html: &str, options: PipelineOptions) -> String {
    Pipeline::new(Config::default(), options)
        .process(html, None, None)
        .expect("build")
        .html
}

/// The inline style of the first element that has the given class.
fn style_of<'a>(html: &'a str, class: &str) -> &'a str {
    let at = html
        .find(&format!(r#"class="{class}""#))
        .unwrap_or_else(|| panic!("no element with class {class}: {html}"));
    let open_end = at + html[at..].find('>').unwrap();
    let tag = &html[html[..at].rfind('<').unwrap()..open_end];
    let start = tag
        .find("style=\"")
        .unwrap_or_else(|| panic!("no style on {tag}"))
        + 7;
    &tag[start..start + tag[start..].find('"').unwrap()]
}

/// Selectors that are a page or text element with no class: `body`, `h1`,
/// `p`, `a:visited`. These restyle the email a fragment is placed in.
fn bare_element_selectors(css: &str) -> Vec<String> {
    const ELEMENTS: &[&str] = &[
        "html", "body", "h1", "h2", "h3", "h4", "h5", "h6", "p", "a", "li", "span", "small", "pre",
        "code", "hr",
    ];
    css.split('}')
        .filter_map(|rule| rule.split('{').next())
        .flat_map(|selectors| selectors.rsplit(['{', ';']).next().unwrap_or("").split(','))
        .map(|selector| selector.trim().to_string())
        .filter(|selector| {
            let element = selector.split(':').next().unwrap_or("");
            ELEMENTS.contains(&element)
        })
        .collect()
}

#[test]
fn the_stylesheet_styles_the_four_components() {
    let css = css(FrameworkCss::Full, &[]).unwrap();
    for selector in [
        "table.blockquote",
        "td.blockquote-inner",
        "td.blockquote-cite",
        "td.alert-inner",
        "table.card",
        "td.card-title",
        "td.card-body",
        ".badge",
    ] {
        assert!(css.contains(selector), "no rule for {selector}");
    }
}

#[test]
fn a_default_build_gives_the_blockquote_its_look() {
    let html = build(
        r#"<blockquote author="Ada"><p>One</p><p>Two</p></blockquote>"#,
        PipelineOptions::default(),
    );
    assert!(
        style_of(&html, "blockquote").contains("border-left:4px solid #cacaca"),
        "{html}"
    );
    let quote = style_of(&html, "blockquote-inner");
    assert!(quote.contains("padding:0 0 0 16px"), "{quote}");
    assert!(!quote.contains("italic"), "{quote}");
    assert!(
        style_of(&html, "blockquote-cite").contains("font-size:14px"),
        "{html}"
    );
}

#[test]
fn the_last_paragraph_of_a_quote_has_no_bottom_margin() {
    let html = build(
        "<blockquote><p>One</p><p>Two</p></blockquote>",
        PipelineOptions::default(),
    );
    let paragraphs: Vec<&str> = html.match_indices("<p ").map(|(i, _)| &html[i..]).collect();
    assert_eq!(paragraphs.len(), 2, "{html}");
    let style = |p: &str| p[..p.find('>').unwrap()].to_string();
    assert!(
        style(paragraphs[0]).contains("margin-bottom:10px"),
        "{html}"
    );
    assert!(style(paragraphs[1]).contains("margin-bottom:0"), "{html}");
}

#[test]
fn a_default_build_gives_alert_card_and_badge_their_look() {
    let html = build(
        r#"<alert type="success">Saved</alert><card title="T">Body</card><badge>New</badge>"#,
        PipelineOptions::default(),
    );
    assert!(
        style_of(&html, "alert-inner").contains("padding:12px 16px"),
        "{html}"
    );
    assert!(
        style_of(&html, "alert-inner").contains("background"),
        "{html}"
    );
    assert!(
        style_of(&html, "card").contains("border:1px solid #e0e0e0"),
        "{html}"
    );
    assert!(
        style_of(&html, "card-title").contains("font-weight:bold"),
        "{html}"
    );
    assert!(
        style_of(&html, "card-body").contains("padding:16px"),
        "{html}"
    );
    let badge = style_of(&html, "badge");
    assert!(badge.contains("display:inline-block"), "{badge}");
    assert!(badge.contains("background:#333"), "{badge}");
}

#[test]
fn a_theme_variable_reaches_the_components() {
    let plain = css(FrameworkCss::Full, &[]).unwrap().to_lowercase();
    let themed = css(FrameworkCss::Full, &[("primary-color", "#F97318")])
        .unwrap()
        .to_lowercase();
    assert!(!plain.contains("#f97318"));
    assert!(
        themed.contains("background:#f97318"),
        "button keeps the default color"
    );
}

#[test]
fn the_quote_can_be_italic_through_a_variable() {
    let html = build(
        "<blockquote>Q</blockquote>",
        PipelineOptions {
            variables: vec![("blockquote-font-style".into(), "italic".into())],
            ..PipelineOptions::default()
        },
    );
    assert!(
        style_of(&html, "blockquote-inner").contains("font-style:italic"),
        "{html}"
    );
}

#[test]
fn a_variable_that_is_not_one_plain_value_is_refused() {
    for (name, value) in [
        ("", "red"),
        ("primary color", "red"),
        ("primary-color;x", "red"),
        ("$primary-color", "red"),
        ("primary-color", ""),
        ("primary-color", "red; @import 'x'"),
        ("primary-color", "red }"),
        ("primary-color", "{ red"),
        ("primary-color", "#{1 + 1}"),
        ("primary-color", "red\nblue"),
        ("primary-color", "url(https://example.com/x.png)"),
        ("primary-color", "red /* note"),
        ("primary-color", "red // note"),
        ("primary-color", "@debug 1"),
        ("primary-color", "a\\b"),
    ] {
        let result = css(FrameworkCss::Full, &[(name, value)]);
        assert!(result.is_err(), "accepted {name:?}: {value:?}");
    }
    let message = css(FrameworkCss::Full, &[("primary-color", "red; x")]).unwrap_err();
    assert!(message.contains("primary-color"), "{message}");
}

#[test]
fn ordinary_values_are_accepted_as_variables() {
    for (name, value) in [
        ("primary-color", "#F97318"),
        ("primary-color", "rgb(249, 115, 24)"),
        ("global-width", "600px"),
        (
            "body-font-family",
            "'Helvetica Neue', Helvetica, Arial, sans-serif",
        ),
        ("global-radius", "0"),
        ("button-margin", "0 0 8px 0"),
    ] {
        let result = css(FrameworkCss::Full, &[(name, value)]);
        assert!(result.is_ok(), "refused {name}: {value}: {result:?}");
    }
}

#[test]
fn the_components_stylesheet_leaves_text_and_the_page_alone() {
    let full = css(FrameworkCss::Full, &[]).unwrap();
    let components = css(FrameworkCss::Components, &[]).unwrap();
    assert!(
        !bare_element_selectors(&full).is_empty(),
        "the full stylesheet styles plain elements"
    );
    assert_eq!(
        bare_element_selectors(&components),
        Vec::<String>::new(),
        "the components stylesheet styles plain elements"
    );
    for selector in [
        "table.button",
        "th.callout-inner",
        "table.blockquote",
        "td.alert-inner",
        "table.card",
        ".badge",
        "table.row",
    ] {
        assert!(components.contains(selector), "no rule for {selector}");
    }
    assert!(components.len() < full.len());
}

#[test]
fn a_fragment_build_stays_a_fragment() {
    let html = build(
        "<p>Hello</p><callout>Hi</callout>",
        PipelineOptions {
            framework_css: FrameworkCss::Components,
            fragment: true,
            ..PipelineOptions::default()
        },
    );
    for tag in ["<html", "<head", "<body", "<!DOCTYPE", "<meta"] {
        assert!(!html.contains(tag), "{tag} in a fragment: {html}");
    }
    assert!(
        html.starts_with("<p>Hello</p>"),
        "text is left to the host email: {html}"
    );
    let callout = style_of(&html, "callout-inner");
    assert!(callout.contains("padding-top:10px"), "{callout}");
    assert!(callout.contains("font-weight:normal"), "{callout}");
}

#[test]
fn a_fragment_build_with_the_full_stylesheet_has_no_page_around_it() {
    let html = build(
        "<p>Hello</p><callout>Hi</callout>",
        PipelineOptions {
            fragment: true,
            ..PipelineOptions::default()
        },
    );
    for tag in ["<html", "<head", "<body"] {
        assert!(!html.contains(tag), "{tag} in a fragment: {html}");
    }
    assert!(html.starts_with("<p style="), "{html}");
}

#[test]
fn a_fragment_build_without_inlining_stays_a_fragment() {
    let html = build(
        "<callout>Hi</callout>",
        PipelineOptions {
            fragment: true,
            inline_css: false,
            framework_css: FrameworkCss::None,
            ..PipelineOptions::default()
        },
    );
    assert!(html.starts_with("<table"), "{html}");
}

#[test]
fn a_whole_email_keeps_its_page() {
    let html = build(
        "<html><head><title>T</title></head><body><callout>Hi</callout></body></html>",
        PipelineOptions::default(),
    );
    assert!(html.contains("<title>T</title>"), "{html}");
    assert!(html.contains("<body"), "{html}");
}

#[test]
fn an_alert_colored_button_gets_no_styles_of_the_alert_component() {
    // `class="alert"` is the alert color of a button; the alert component
    // also has the class `alert`.
    let options = PipelineOptions {
        variables: vec![("alert-box-margin-bottom".to_string(), "41px".to_string())],
        ..PipelineOptions::default()
    };
    let html = build(
        r#"<button class="alert" href="https://example.com">Stop</button><alert>Note</alert>"#,
        options,
    );
    assert!(
        !style_of(&html, "button alert").contains("41px"),
        "{}",
        style_of(&html, "button alert")
    );
    assert!(
        style_of(&html, "alert alert-info").contains("41px"),
        "{}",
        style_of(&html, "alert alert-info")
    );
}

#[test]
fn a_variable_cannot_close_the_style_block_or_call_a_function() {
    for value in [
        r#""</style><script>alert(1)</script>""#,
        "red<b",
        "a>b",
        r#"unquote("ur" + "l(http:/" + "/evil.example/x.png)")"#,
        "if(true, red, blue)",
        "RGB(1, 2, 3)",
        "URL(x)",
        "red !important",
        "lighten(red, 10%)",
        "1 + 1",
        "1 * 2",
        "http://example.com/x.png",
        "a&b",
        "a=b",
        "a:b",
        "a?b",
        "[a]",
        "a~b",
        "a`b",
        "a|b",
        "a^b",
    ] {
        let result = css(FrameworkCss::Full, &[("body-font-family", value)]);
        assert!(result.is_err(), "accepted {value:?}");
    }
}

#[test]
fn color_functions_are_accepted_as_variables() {
    for (name, value) in [
        ("primary-color", "rgb(249, 115, 24)"),
        ("primary-color", "rgba(249, 115, 24, 0.5)"),
        ("primary-color", "hsl(24, 95%, 53%)"),
        ("primary-color", "hsla(24, 95%, 53%, 0.5)"),
        ("global-margin", "-1px"),
        ("button-margin", "10px 20px"),
        ("body-font-family", "\"Open Sans\", Arial, sans-serif"),
    ] {
        let result = css(FrameworkCss::Full, &[(name, value)]);
        assert!(result.is_ok(), "refused {name}: {value}: {result:?}");
    }
}

#[test]
fn a_variable_the_stylesheet_does_not_have_is_refused_with_the_nearest_name() {
    let message = css(FrameworkCss::Full, &[("primary-colour", "#f00")]).unwrap_err();
    assert!(message.contains("primary-colour"), "{message}");
    assert!(message.contains("primary-color"), "{message}");
    let message = css(FrameworkCss::Full, &[("nothing-like-this", "1")]).unwrap_err();
    assert!(message.contains("nothing-like-this"), "{message}");
}

#[test]
fn a_fragment_keeps_a_style_block_inside_its_conditional_comment() {
    let options = PipelineOptions {
        fragment: true,
        ..PipelineOptions::default()
    };
    let html = build(
        "<html><head><!--[if mso]><style>.x{font-family:Arial !important}</style><![endif]--></head><body><p>Hello</p></body></html>",
        options,
    );
    let at = html.find(".x{").unwrap_or_else(|| panic!("{html}"));
    let before = &html[..at];
    assert!(
        before
            .rfind("<!--[if mso]>")
            .is_some_and(|open| before[open..].find("<![endif]-->").is_none()),
        "{html}"
    );
}
