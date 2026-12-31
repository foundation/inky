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
fn text_takes_the_font_of_the_system_it_is_read_on() {
    let html = with_variables(
        r##"<container><row><columns><h1 class="title">Hi</h1><p class="text">Text</p></columns></row></container>"##,
        &[],
    );
    let stack =
        "font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif";
    for class in ["title", "text"] {
        let style = style_of(&html, class);
        assert!(style.contains(stack), "{class}: {style}");
    }
}

#[test]
fn text_gets_no_hyphens_from_the_stylesheet() {
    // A mail client hyphenates when the email names its language, and a
    // short line then breaks "do-mains". A word that is too long for its
    // cell still breaks.
    let html = with_variables(
        r##"<container><row><columns><p class="text">Text</p></columns></row></container>"##,
        &[],
    );
    assert!(!html.contains("hyphens:auto"), "{html}");
    assert!(html.contains("word-wrap:break-word"), "{html}");
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let css = css(mode, &[]).unwrap();
        assert!(!css.contains("hyphens:auto"), "{css}");
    }
}

/// The color the stylesheet gives a link in the given state, as `a:hover`.
fn link_state_color(css: &str, state: &str) -> String {
    let rule = format!("a:{state}{{color:");
    let at = css.find(&rule).unwrap_or_else(|| panic!("no rule {rule}")) + rule.len();
    css[at..at + css[at..].find(['}', ';']).unwrap()].to_string()
}

#[test]
fn the_hover_color_of_a_link_follows_the_link_color() {
    let default = css(FrameworkCss::Full, &[]).unwrap();
    let dark = css(FrameworkCss::Full, &[("anchor-color", "#1c1917")]).unwrap();
    for state in ["hover", "active"] {
        assert_ne!(
            link_state_color(&dark, state),
            link_state_color(&default, state),
            "a:{state} kept the color of the primary color"
        );
    }
    // A theme that sets only the primary color gets the same hover color as
    // before: the link color follows the primary color.
    let primary = css(FrameworkCss::Full, &[("primary-color", "#1c1917")]).unwrap();
    assert_eq!(
        link_state_color(&primary, "hover"),
        link_state_color(&dark, "hover")
    );
}

#[test]
fn a_link_in_a_paragraph_gets_no_margin_of_its_own() {
    let html = with_variables(
        r##"<container><row><columns><p>In <a class="inside" href="https://example.com/">a paragraph</a></p></columns></row></container>"##,
        &[],
    );
    let style = style_of(&html, "inside").to_lowercase();
    assert!(!style.contains("margin"), "{style}");
    // `default` is not a value of a margin: a mail client drops it.
    let css = css(FrameworkCss::Full, &[]).unwrap().to_lowercase();
    assert!(!css.contains("margin:default"), "a margin of `default`");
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

// --- divider ---

#[test]
fn a_built_divider_keeps_the_height_of_its_space() {
    let html = build("<divider></divider>", PipelineOptions::default());
    let style = style_of(&html, "divider-space");
    for declaration in ["font-size:20px", "line-height:20px"] {
        assert!(style.contains(declaration), "{declaration}: {style}");
    }
    assert_eq!(
        html.matches(r#"class="divider-space""#).count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches(r#"height="20""#).count(), 2, "{html}");
}

#[test]
fn the_line_of_a_divider_has_no_margin() {
    // A margin on a table cell does nothing.
    let css = css(FrameworkCss::Components, &[]).unwrap();
    let rule = css
        .split('}')
        .find(|rule| rule.trim_start().starts_with("table.divider th{"))
        .unwrap_or_else(|| panic!("no rule for the line: {css}"));
    assert!(rule.contains("border-top:1px solid"), "{rule}");
    assert!(!rule.to_lowercase().contains("margin"), "{rule}");
}

#[test]
fn the_stylesheet_has_no_variable_for_the_space_of_a_divider() {
    // The space is the `spacing` attribute. `divider-margin` was a margin
    // on a table cell, which does nothing.
    assert!(scss::variable("divider-margin").is_err());
    assert!(scss::variable("divider-spacing").is_err());
    let css = css(FrameworkCss::Components, &[]).unwrap();
    assert!(!css.contains("divider-space"), "{css}");
}

// --- dark mode ---

/// The rules inside `@media (prefers-color-scheme: dark)`.
fn dark_rules(css: &str) -> &str {
    let Some(start) = css.find("@media (prefers-color-scheme: dark){") else {
        return "";
    };
    let body = &css[start..];
    &body[..body.find("}}").map_or(body.len(), |end| end + 2)]
}

/// True when a rule of `rules` has `selector` in its selector list and
/// holds `declaration`.
fn a_rule_sets(rules: &str, selector: &str, declaration: &str) -> bool {
    rules.split('}').any(|rule| {
        let Some((selectors, declarations)) = rule.rsplit_once('{') else {
            return false;
        };
        // The first rule of a media query has the query before its selectors.
        let selectors = selectors.rsplit('{').next().unwrap_or(selectors);
        selectors.split(',').any(|one| one.trim() == selector) && declarations.contains(declaration)
    })
}

#[test]
fn a_component_that_goes_dark_sets_the_color_of_its_own_text() {
    // Without the page styles the text has the color of the email around
    // the component, which may be a dark one.
    let css = css(FrameworkCss::Components, &[]).unwrap();
    let dark = dark_rules(&css);
    for selector in [
        "th.callout-inner",
        "th.callout-inner p",
        "th.callout-inner h1",
        "th.callout-inner li",
        "td.alert-inner",
        "td.alert-inner p",
        ".container",
        ".container td",
        ".wrapper-inner",
    ] {
        assert!(
            a_rule_sets(dark, selector, "color:#f0f0f0!important"),
            "{selector}: {dark}"
        );
    }
}

#[test]
fn the_page_under_a_short_email_goes_dark_too() {
    // The page styles give `html` the light page color. A mail shorter
    // than its window ends in a strip of it when only `body` goes dark.
    let full = css(FrameworkCss::Full, &[("dark-body-background", "#101112")]).unwrap();
    let dark = dark_rules(&full);
    assert!(
        a_rule_sets(dark, "html", "background-color:#101112!important"),
        "{dark}"
    );
    assert!(
        a_rule_sets(dark, "body", "background-color:#101112!important"),
        "{dark}"
    );

    // Without the page styles `html` has no color to take back.
    let components = css(FrameworkCss::Components, &[]).unwrap();
    assert!(!a_rule_sets(dark_rules(&components), "html", ""));
}

#[test]
fn a_transparent_container_stays_transparent_in_dark_mode() {
    // A container with no background is a place on the page, not a sheet:
    // the logo above the sheet, the footer below it.
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let default = css(mode, &[]).unwrap();
        assert!(a_rule_sets(
            dark_rules(&default),
            ".container",
            "background-color:#2d2d2d!important"
        ));
        let clear = css(mode, &[("container-background", "transparent")]).unwrap();
        let dark = dark_rules(&clear);
        assert!(
            !a_rule_sets(dark, ".container", "background-color"),
            "{dark}"
        );
        // It does not go dark, so it does not set the color of its text.
        assert!(!a_rule_sets(dark, ".container", "color:#f0f0f0"), "{dark}");
        assert!(a_rule_sets(dark, ".wrapper-inner", "background-color"));
    }
}

#[test]
fn a_card_with_a_background_goes_dark() {
    // A white card under the light text of dark mode cannot be read.
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let default = css(mode, &[]).unwrap();
        assert!(!a_rule_sets(
            dark_rules(&default),
            "table.card",
            "background-color"
        ));
        let white = css(mode, &[("card-background", "#ffffff")]).unwrap();
        let dark = dark_rules(&white);
        assert!(
            a_rule_sets(dark, "table.card", "background-color:#2d2d2d!important"),
            "{dark}"
        );
    }
    // Without the page styles, a card that goes dark sets its own text.
    let white = css(FrameworkCss::Components, &[("card-background", "#ffffff")]).unwrap();
    let dark = dark_rules(&white);
    for selector in ["table.card", "table.card p", "table.card td"] {
        assert!(
            a_rule_sets(dark, selector, "color:#f0f0f0!important"),
            "{selector}: {dark}"
        );
    }
}

#[test]
fn a_quote_with_a_background_goes_dark() {
    // A light tint under the light text of dark mode cannot be read.
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        // A quote with no background has nothing to change.
        let default = css(mode, &[]).unwrap();
        let dark = dark_rules(&default);
        assert!(
            !a_rule_sets(dark, "table.blockquote", "background-color"),
            "{dark}"
        );
        // The `background` attribute gives one quote a background.
        assert!(
            a_rule_sets(
                dark,
                "table.blockquote.has-background",
                "background-color:#3a3a3a!important"
            ),
            "{dark}"
        );
        // The theme gives every quote a background.
        let tinted = css(mode, &[("blockquote-background", "#fff4ed")]).unwrap();
        let dark = dark_rules(&tinted);
        assert!(
            a_rule_sets(
                dark,
                "table.blockquote",
                "background-color:#3a3a3a!important"
            ),
            "{dark}"
        );
    }
}

#[test]
fn a_quote_that_goes_dark_sets_the_color_of_its_own_text() {
    // Without the page styles the text has the color of the email around
    // the quote. The author line keeps its muted color: it is not inside
    // the cell of the quote.
    let default = css(FrameworkCss::Components, &[]).unwrap();
    let dark = dark_rules(&default);
    for selector in [
        "table.blockquote.has-background td.blockquote-inner",
        "table.blockquote.has-background td.blockquote-inner p",
    ] {
        assert!(
            a_rule_sets(dark, selector, "color:#f0f0f0!important"),
            "{selector}: {dark}"
        );
    }
    assert!(
        !a_rule_sets(dark, "table.blockquote td.blockquote-inner", "color"),
        "{dark}"
    );

    let tinted = css(
        FrameworkCss::Components,
        &[("blockquote-background", "#fff4ed")],
    )
    .unwrap();
    let dark = dark_rules(&tinted);
    for selector in [
        "table.blockquote td.blockquote-inner",
        "table.blockquote td.blockquote-inner p",
    ] {
        assert!(
            a_rule_sets(dark, selector, "color:#f0f0f0!important"),
            "{selector}: {dark}"
        );
    }
    assert!(
        a_rule_sets(dark, "td.blockquote-cite", "color:#a0a0a0!important"),
        "{dark}"
    );
}

#[test]
fn small_print_is_muted_in_dark_mode() {
    let css = css(FrameworkCss::Full, &[]).unwrap();
    let dark = dark_rules(&css);
    for selector in ["small", ".small"] {
        assert!(
            a_rule_sets(dark, selector, "color:#a0a0a0!important"),
            "{selector}: {dark}"
        );
    }
}

#[test]
fn a_component_that_goes_dark_sets_the_color_of_its_links() {
    // The link color of the email around the component is made for a light
    // background.
    let css = css(FrameworkCss::Components, &[]).unwrap();
    let dark = dark_rules(&css);
    for selector in [
        "th.callout-inner a",
        "td.alert-inner a",
        ".container a",
        ".wrapper-inner a",
    ] {
        assert!(
            a_rule_sets(dark, selector, "color:#5ab5f7!important"),
            "{selector}: {dark}"
        );
    }
    // A button keeps the color of its own text.
    for selector in [
        "th.callout-inner table.button a",
        ".container table.button a",
    ] {
        assert!(
            a_rule_sets(dark, selector, "color:#fefefe!important"),
            "{selector}: {dark}"
        );
    }
}

/// What is inside each `:not(...)` of a stylesheet.
fn inside_each_not(css: &str) -> Vec<&str> {
    css.split(":not(")
        .skip(1)
        .map(|rest| {
            let mut depth = 1;
            let end = rest
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .map_or(rest.len(), |(at, _)| at);
            &rest[..end]
        })
        .collect()
}

#[test]
fn no_selector_has_a_combinator_or_a_list_inside_not() {
    // Gmail does not read `:not(table.button a)` or `:not(.a, .b)`. It then
    // drops the whole style block, and with it the phone rules, and takes
    // every class out of the email.
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let css = css(mode, &[]).unwrap();
        let all = inside_each_not(&css);
        assert!(!all.is_empty(), "the test reads no :not() at all");
        for inside in all {
            assert!(
                !inside.contains([' ', ',', '>', '+', '~']),
                ":not({inside}) is more than one simple selector"
            );
        }
    }
}

#[test]
fn the_dark_link_color_follows_its_variable() {
    let css = css(FrameworkCss::Components, &[("dark-link-color", "#ffcc01")]).unwrap();
    assert!(a_rule_sets(
        dark_rules(&css),
        "th.callout-inner a",
        "color:#ffcc01!important"
    ));
}

#[test]
fn the_whole_stylesheet_colors_dark_links_through_its_page_rule() {
    let css = css(FrameworkCss::Full, &[]).unwrap();
    let dark = dark_rules(&css);
    assert!(a_rule_sets(dark, "a", "color:#5ab5f7!important"), "{dark}");
    // One rule for the page, not one for each component.
    assert!(!a_rule_sets(dark, ".container a", "color"), "{dark}");
}

#[test]
fn a_button_keeps_the_color_of_its_text_in_dark_mode() {
    // The link of a button has the color of the button text. The link
    // color of dark mode on it gives light blue text on a blue button, so
    // a second rule gives the link of a button its own color back.
    let default = css(FrameworkCss::Full, &[]).unwrap();
    let dark = dark_rules(&default);
    assert!(
        a_rule_sets(dark, "table.button a", "color:#fefefe!important"),
        "{dark}"
    );
    assert!(
        !a_rule_sets(dark, "table.button a", "color:#5ab5f7"),
        "{dark}"
    );
    // The color is the one of the theme.
    let themed = css(FrameworkCss::Full, &[("button-color", "#123456")]).unwrap();
    let dark = dark_rules(&themed);
    assert!(
        a_rule_sets(dark, "table.button a", "color:#123456!important"),
        "{dark}"
    );
    // Outlook gets the same two rules.
    for selector in ["[data-ogsc] table.button a", "[data-ogsb] table.button a"] {
        assert!(
            a_rule_sets(&default, selector, "color:#fefefe!important"),
            "{selector}"
        );
    }
}

#[test]
fn a_hollow_button_gets_the_dark_link_color() {
    // A hollow button has no background: its text is on the dark page, in
    // a color made for a light one.
    let full = css(FrameworkCss::Full, &[]).unwrap();
    assert!(
        a_rule_sets(
            dark_rules(&full),
            "table.button.hollow a",
            "color:#5ab5f7!important"
        ),
        "{}",
        dark_rules(&full)
    );
    let components = css(FrameworkCss::Components, &[]).unwrap();
    assert!(
        a_rule_sets(
            dark_rules(&components),
            "th.callout-inner table.button.hollow a",
            "color:#5ab5f7!important"
        ),
        "{}",
        dark_rules(&components)
    );
}

/// The inline styles of a built button: of its inner table, of the cell
/// that has the color, and of its link.
fn button_styles(html: &str) -> (&str, &str, &str) {
    fn style_after<'a>(html: &'a str, tag: &str) -> (&'a str, &'a str) {
        let at = html.find(tag).unwrap_or_else(|| panic!("no {tag}: {html}"));
        let open = &html[at..at + html[at..].find('>').unwrap()];
        let style = open
            .split("style=\"")
            .nth(1)
            .map_or("", |s| &s[..s.find('"').unwrap()]);
        (style, &html[at + open.len()..])
    }
    let button = &html[html.find(r#"class="button"#).expect("no button")..];
    let (table, rest) = style_after(button, "<table");
    let (cell, rest) = style_after(rest, "<td");
    let (link, _) = style_after(rest, "<a");
    (table, cell, link)
}

fn themed(html: &str, variables: &[(&str, &str)]) -> String {
    let options = PipelineOptions {
        variables: variables
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        ..PipelineOptions::default()
    };
    build(html, options)
}

const BUTTON: &str = r#"<button href="https://example.com">Go</button>"#;

#[test]
fn a_button_is_square_until_the_theme_gives_a_radius() {
    let html = themed(BUTTON, &[]);
    let (table, cell, link) = button_styles(&html);
    assert!(table.contains("border-collapse:collapse"), "{table}");
    assert!(!cell.contains("border-radius"), "{cell}");
    assert!(!link.contains("border-radius"), "{link}");
    assert_eq!(variable("button-radius").default, "0");
}

#[test]
fn every_button_takes_the_radius_of_the_theme() {
    let html = themed(BUTTON, &[("button-radius", "8px")]);
    let (table, cell, _) = button_styles(&html);
    assert!(cell.contains("border-radius:8px"), "{cell}");
    // The cell has a border, and a cell with a border has round corners
    // only in a table whose borders are separate.
    assert!(table.contains("border-collapse:separate"), "{table}");
    assert!(!table.contains("border-collapse:collapse"), "{table}");
    assert!(cell.contains("border:2px solid"), "{cell}");
}

#[test]
fn a_radius_of_zero_with_a_unit_is_a_square_button() {
    let html = themed(BUTTON, &[("button-radius", "0px")]);
    let (table, cell, _) = button_styles(&html);
    assert!(table.contains("border-collapse:collapse"), "{table}");
    assert!(!cell.contains("border-radius"), "{cell}");
}

#[test]
fn a_hollow_button_has_the_radius_on_its_link() {
    // The border of a hollow button is the border of its link.
    let html = themed(
        r#"<button hollow href="https://example.com">Go</button>"#,
        &[("button-radius", "8px")],
    );
    let (_, cell, link) = button_styles(&html);
    assert!(link.contains("border-radius:8px"), "{link}");
    assert!(link.contains("border:1px solid"), "{link}");
    assert!(cell.contains("border:none"), "{cell}");
}

#[test]
fn the_radius_of_a_button_reaches_the_components_stylesheet() {
    let options = PipelineOptions {
        framework_css: FrameworkCss::Components,
        variables: vec![("button-radius".to_string(), "8px".to_string())],
        ..PipelineOptions::default()
    };
    let html = build(BUTTON, options);
    let (table, cell, _) = button_styles(&html);
    assert!(cell.contains("border-radius:8px"), "{cell}");
    assert!(table.contains("border-collapse:separate"), "{table}");
}

#[test]
fn the_stylesheet_has_one_variable_for_the_corners_of_a_button() {
    let names = scss::variable_names();
    assert!(names.contains(&"button-radius"));
    assert!(!names.contains(&"button-rounded"));
    // The pill radius that `button-rounded` took its value from.
    assert!(!names.contains(&"global-rounded"));
    let css = css(FrameworkCss::Full, &[]).unwrap();
    assert!(
        !css.contains("button.radius"),
        "a rule for the class radius"
    );
    assert!(
        !css.contains("button.rounded"),
        "a rule for the class rounded"
    );
}

#[test]
fn a_card_shows_its_border_and_its_round_corners() {
    // A browser paints no border on a table that has collapsed borders,
    // round corners and hidden overflow together.
    let html = build("<card><p>Card text</p></card>", PipelineOptions::default());
    let style = style_of(&html, "card");
    assert!(style.contains("border-collapse:separate"), "{style}");
    assert!(!style.contains("border-collapse:collapse"), "{style}");
    assert!(style.contains("border:1px solid #e0e0e0"), "{style}");
    assert!(style.contains("border-radius:3px"), "{style}");
}

#[test]
fn the_dark_text_color_follows_its_variable() {
    let css = css(FrameworkCss::Components, &[("dark-font-color", "#ffeecc")]).unwrap();
    assert!(a_rule_sets(
        dark_rules(&css),
        "th.callout-inner p",
        "color:#fec!important"
    ));
}

#[test]
fn the_whole_stylesheet_colors_dark_text_through_its_page_rules() {
    let css = css(FrameworkCss::Full, &[]).unwrap();
    let dark = dark_rules(&css);
    assert!(a_rule_sets(dark, "th", "color:#f0f0f0!important"), "{dark}");
    assert!(!dark.contains("th.callout-inner p"), "{dark}");
}

#[test]
fn the_dark_mode_variable_leaves_the_dark_rules_out() {
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let on = css(mode, &[]).unwrap();
        assert!(on.contains("prefers-color-scheme: dark"));
        let off = css(mode, &[("dark-mode", "false")]).unwrap();
        assert!(!off.contains("prefers-color-scheme"), "{off}");
        // Content for dark mode only stays hidden.
        assert!(off.contains(".dark-shown{display:none}"), "{off}");
    }
}

#[test]
fn a_build_without_dark_mode_gets_no_color_scheme_meta_tags() {
    let html = build(
        "<html><head></head><body><container><p>x</p></container></body></html>",
        PipelineOptions {
            variables: vec![("dark-mode".to_string(), "false".to_string())],
            ..PipelineOptions::default()
        },
    );
    assert!(!html.contains("color-scheme"), "{html}");
}

// --- the list of variables ---

fn variable(name: &str) -> &'static scss::VariableInfo {
    scss::variables()
        .iter()
        .find(|variable| variable.name == name)
        .unwrap_or_else(|| panic!("no variable {name}"))
}

#[test]
fn the_variables_are_listed_with_their_default_and_group() {
    let primary = variable("primary-color");
    assert_eq!(primary.default, "#006bbb");
    assert_eq!(primary.group, "Global");

    assert_eq!(variable("grid-column-count").group, "Grid");
    assert_eq!(variable("card-padding").group, "Card");
    // A default may be another variable, or more than one line long.
    assert_eq!(variable("body-background").default, "$light-gray");
    let padding = variable("button-padding");
    assert!(
        padding.default.starts_with("( tiny: 4px 8px 4px 8px,"),
        "{}",
        padding.default
    );
    assert!(!padding.default.contains('\n'));
}

#[test]
fn the_dark_mode_variables_say_what_they_color() {
    let font = variable("dark-font-color");
    assert_eq!(font.group, "Dark mode");
    assert_eq!(font.default, "#f0f0f0");
    assert_eq!(font.description.as_deref(), Some("The color of text."));
    for name in [
        "dark-mode",
        "dark-body-background",
        "dark-container-background",
        "dark-muted-color",
        "dark-border-color",
        "dark-link-color",
    ] {
        assert!(variable(name).description.is_some(), "{name}");
        assert_eq!(variable(name).group, "Dark mode", "{name}");
    }
}

#[test]
fn a_comment_above_a_variable_is_its_description() {
    assert_eq!(
        variable("inky-page-styles").description.as_deref(),
        Some("Rules for the page itself (html, body) and for plain text elements. The components-only stylesheet turns them off.")
    );
    // A heading is not a description.
    assert_eq!(variable("grid-column-count").description, None);
}

#[test]
fn each_variable_is_listed_once_and_can_be_set() {
    let mut names: Vec<&str> = scss::variables().iter().map(|v| v.name.as_str()).collect();
    let listed = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), listed);
    assert_eq!(names, scss::variable_names());
    assert!(listed > 140, "{listed}");
}

// --- the grid in a layout that is not Inky's ---
//
// The page of an Inky email is `table.body`. A host with a layout of its
// own has no such table, so the components-only stylesheet cannot ask for
// it: a rule that does never applies there.

/// Two columns that stack on a phone.
const TWO_COLUMNS: &str = r#"<!doctype html><html><head><title>t</title></head><body><row><columns small="12" large="6">a</columns><columns small="12" large="6">b</columns></row></body></html>"#;

fn components(variables: &[(&str, &str)]) -> PipelineOptions {
    PipelineOptions {
        framework_css: FrameworkCss::Components,
        trim_css: true,
        variables: variables
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        ..PipelineOptions::default()
    }
}

#[test]
fn in_a_layout_that_is_not_inky_s_a_row_has_no_gutter_on_its_outside() {
    let html = build(TWO_COLUMNS, components(&[]));
    // The host has its own space at the sides. The gap between the
    // columns stays: 8px on each side of it.
    let first = style_of(&html, "small-12 large-6 columns first");
    assert!(first.contains("padding-left:0"), "{first}");
    assert!(first.contains("padding-right:8px"), "{first}");
    let last = style_of(&html, "small-12 large-6 columns last");
    assert!(last.contains("padding-left:8px"), "{last}");
    assert!(last.contains("padding-right:0"), "{last}");
}

#[test]
fn stacked_columns_line_up_with_the_content_around_them() {
    let html = build(TWO_COLUMNS, components(&[]));
    // On a phone each column is a line of its own, so it has no space at
    // its sides, whatever it has side by side.
    assert!(
        html.contains("td.columns.small-12,th.columns.small-12{padding-left:0!important;padding-right:0!important}"),
        "{html}"
    );
}

#[test]
fn columns_side_by_side_on_a_phone_keep_the_gap_between_them() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    for rule in [
        "td.columns,td.column,th.columns,th.column{height:auto!important;box-sizing:border-box;padding-left:8px!important;padding-right:8px!important}",
        "td.columns.first,td.column.first,th.columns.first,th.column.first{padding-left:0!important}",
        "td.columns.last,td.column.last,th.columns.last,th.column.last{padding-right:0!important}",
    ] {
        assert!(css.contains(rule), "{rule}");
    }
}

#[test]
fn a_whole_email_keeps_the_gutter_on_the_outside_of_a_row() {
    let html = build(TWO_COLUMNS, PipelineOptions::default());
    let first = style_of(&html, "small-12 large-6 columns first");
    assert!(first.contains("padding-left:16px"), "{first}");
    assert!(first.contains("padding-right:8px"), "{first}");
    let last = style_of(&html, "small-12 large-6 columns last");
    assert!(last.contains("padding-left:8px"), "{last}");
    assert!(last.contains("padding-right:16px"), "{last}");
}

#[test]
fn the_outer_gutter_is_a_variable_in_both_stylesheets() {
    // A host that wants the gutter back.
    let html = build(TWO_COLUMNS, components(&[("global-gutter-outer", "16px")]));
    let first = style_of(&html, "small-12 large-6 columns first");
    assert!(first.contains("padding-left:16px"), "{first}");
    assert!(
        html.contains("td.columns,th.columns{height:auto!important;box-sizing:border-box;padding-left:16px!important;padding-right:16px!important}"),
        "{html}"
    );

    // A whole email whose container has its own padding.
    let html = build(
        TWO_COLUMNS,
        PipelineOptions {
            variables: vec![("global-gutter-outer".to_string(), "0".to_string())],
            ..PipelineOptions::default()
        },
    );
    let first = style_of(&html, "small-12 large-6 columns first");
    assert!(first.contains("padding-left:0"), "{first}");
    assert!(first.contains("padding-right:8px"), "{first}");
    assert!(
        html.contains("table.body td.columns.small-12,"),
        "the phone rule must outweigh `table.body .columns`: {html}"
    );
}

#[test]
fn the_outer_gutter_is_listed_with_what_it_is_for() {
    let variable = variable("global-gutter-outer");
    assert_eq!(variable.group, "Global");
    assert_eq!(variable.default, "if($inky-page-styles, $global-gutter, 0)");
    assert!(variable.description.is_some());
}

#[test]
fn a_collapsed_row_and_an_offset_follow_the_outer_gutter() {
    let css_of = |mode| css(mode, &[]).unwrap();
    let css = css_of(FrameworkCss::Components);
    // 580 / 12 * 6 - 16 = 274. A collapsed first column takes the half
    // gutter of its inner side and no outer gutter: 274 + 8.
    assert!(css.contains("th.large-6.last{width:282px}"));
    // An offset of 1 on a first column: one empty column (32.33 + 16)
    // and no outer gutter.
    assert!(
        css.contains(
            "td.large-offset-1.first,th.large-offset-1.first{padding-left:48.3333333333px}"
        ),
        "no offset rule for a first column"
    );

    let full = css_of(FrameworkCss::Full);
    assert!(full.contains("th.large-6.last{width:298px}"));
    assert!(!full.contains("td.large-offset-1.first,th.large-offset-1.first{"));
}

#[test]
fn the_components_stylesheet_asks_for_the_page_table_only_for_the_page() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    let mut left = css.as_str();
    while let Some(at) = left.find("table.body") {
        left = &left[at + "table.body".len()..];
        // The table itself, and the rules for every image and every
        // `<center>` of the page.
        assert!(
            left.starts_with('{') || left.starts_with(" img{") || left.starts_with(" center{"),
            "table.body{}",
            &left[..left.len().min(80)]
        );
    }
    // The grid's rule for a column inside a column.
    assert!(!css.contains(".body .column"), "{css}");
}

#[test]
fn the_phone_rules_of_the_components_stylesheet_name_the_components() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    for rule in [
        "table.container{width:95%!important}",
        ".collapse>tbody>tr>.columns,.collapse>tbody>tr>.column{padding-left:0!important;padding-right:0!important}",
        "td.small-offset-6,th.small-offset-6{margin-left:50%!important;Margin-left:50%!important}",
        "table.columns td.expander,table.columns th.expander{display:none!important}",
        "td.right-text-pad,th.right-text-pad,td.text-pad-right,th.text-pad-right{padding-left:10px!important}",
        "td.left-text-pad,th.left-text-pad,td.text-pad-left,th.text-pad-left{padding-right:10px!important}",
        "{table.container .show-for-large{display:none!important;",
        "{table.container .hide-for-large,table.container .row.hide-for-large{display:table!important;",
    ] {
        assert!(css.contains(rule), "{rule}");
    }
}

#[test]
fn the_whole_stylesheet_keeps_its_rules_for_the_page_table() {
    let css = css(FrameworkCss::Full, &[]).unwrap();
    for rule in [
        "table.body .columns,table.body .column{height:auto!important;",
        "table.body .container{width:95%!important}",
        "table.body .collapse>tbody>tr>.columns,",
        "table.body td.small-offset-6,table.body th.small-offset-6{",
        "table.body table.columns td.expander,",
        "table.body .right-text-pad,table.body .text-pad-right{",
        "table.body table.container .show-for-large{",
    ] {
        assert!(css.contains(rule), "{rule}");
    }
    assert!(!css.contains("td.columns,td.column,th.columns,th.column{height:auto"));
    // Stacked or not, every column of a whole email has the same sides.
    assert!(!css.contains(".small-12{padding-left"));
}

#[test]
fn a_row_inside_a_column_has_widths_in_percent_in_any_layout() {
    let nested = r#"<row><columns large="12"><row><columns large="6" class="inner">a</columns><columns large="6">b</columns></row></columns></row>"#;
    let in_a_host = build(
        nested,
        PipelineOptions {
            fragment: true,
            framework_css: FrameworkCss::Components,
            ..PipelineOptions::default()
        },
    );
    let in_an_inky_page = build(
        &format!(
            r#"<html><head></head><body><table class="body"><tr><td>{nested}</td></tr></table></body></html>"#
        ),
        PipelineOptions::default(),
    );
    for html in [&in_a_host, &in_an_inky_page] {
        let style = style_of(html, "inner small-12 large-6 columns first");
        assert!(style.contains("width:50%"), "{style}");
    }
}

// --- Outlook's own dark mode ---
//
// Outlook.com and the Outlook apps have a dark mode of their own, which
// can be on while the system is light. They mark what they recolor with
// `data-ogsc` (text) and `data-ogsb` (background).

/// The rules for what Outlook has recolored.
fn outlook_dark_rules(css: &str) -> &str {
    let marker = "@media screen{[data-ogsc] ";
    let Some(start) = css.find(marker) else {
        return "";
    };
    let rules = &css[start..];
    let end = rules.find("}}").map_or(rules.len(), |end| end + 2);
    &rules[..end]
}

#[test]
fn the_dark_rules_also_apply_where_outlook_recolors_the_email() {
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let css = css(mode, &[]).unwrap();
        let outlook = outlook_dark_rules(&css);
        for rule in [
            "[data-ogsc] .container,[data-ogsb] .container{background-color:#2d2d2d!important}",
            "[data-ogsc] table.card,[data-ogsb] table.card{border-color:#444!important}",
            "[data-ogsc] .dark-hidden,[data-ogsb] .dark-hidden{display:none!important}",
        ] {
            assert!(outlook.contains(rule), "{rule}: {outlook}");
        }
    }
}

#[test]
fn outlook_s_dark_rules_are_the_same_rules_as_the_other_dark_rules() {
    let css = css(FrameworkCss::Full, &[]).unwrap();
    let count = |rules: &str| rules.matches("!important").count();
    assert!(count(dark_rules(&css)) > 20);
    // One rule is not Outlook's: the color of `html`, which is the page of
    // Outlook itself there and not a part of the mail.
    assert!(a_rule_sets(dark_rules(&css), "html", "!important"));
    assert!(!outlook_dark_rules(&css).contains("html"));
    assert_eq!(count(outlook_dark_rules(&css)) + 1, count(dark_rules(&css)));
}

#[test]
fn outlook_s_dark_rules_leave_the_text_of_a_component_to_outlook() {
    // Without the page styles, a component that goes dark sets the color
    // of its own text. Outlook has made that text light already, and the
    // rule is the longest of all, so it is not repeated.
    let css = css(FrameworkCss::Components, &[]).unwrap();
    assert!(a_rule_sets(
        dark_rules(&css),
        ".container h1",
        "color:#f0f0f0!important"
    ));
    let outlook = outlook_dark_rules(&css);
    assert!(!outlook.contains(".container h1"), "{outlook}");
    assert!(
        outlook.len() < dark_rules(&css).len() * 2,
        "{}",
        outlook.len()
    );
}

#[test]
fn outlook_s_dark_rules_use_the_attribute_alone() {
    // Outlook does not read an attribute selector that is joined to a
    // class (`.body[data-ogsb]`): it must stand alone.
    let css = css(FrameworkCss::Full, &[]).unwrap();
    let outlook = outlook_dark_rules(&css);
    assert!(outlook.contains("[data-ogsb] "));
    let mut left = outlook;
    while let Some(at) = left.find("[data-ogs") {
        let before = left[..at].chars().last();
        assert!(
            matches!(before, Some('{' | ',' | '}')),
            "{}",
            &left[..at + 12]
        );
        assert!(
            left[at..].starts_with("[data-ogsc] ") || left[at..].starts_with("[data-ogsb] "),
            "{}",
            &left[at..at + 20]
        );
        left = &left[at + 1..];
    }
}

#[test]
fn outlook_s_dark_rules_are_still_there_after_inlining() {
    // Inlining keeps only the rules inside an at-rule.
    let html = build(
        r#"<html lang="en"><head></head><body><container><callout>Hi</callout></container></body></html>"#,
        PipelineOptions::default(),
    );
    assert!(
        html.contains(
            "[data-ogsc] .container,[data-ogsb] .container{background-color:#2d2d2d!important}"
        ),
        "{html}"
    );
}

#[test]
fn outlook_s_dark_rules_can_be_turned_off() {
    let alone = css(FrameworkCss::Full, &[("dark-mode-outlook", "false")]).unwrap();
    assert!(!alone.contains("data-ogs"));
    assert!(alone.contains("@media (prefers-color-scheme: dark){"));

    let none = css(FrameworkCss::Full, &[("dark-mode", "false")]).unwrap();
    assert!(!none.contains("data-ogs"));
    assert!(!none.contains("prefers-color-scheme"));
}

#[test]
fn outlook_s_dark_rules_keep_only_the_classes_in_use() {
    let html = build(
        r#"<html lang="en"><head></head><body><container>Hi</container></body></html>"#,
        PipelineOptions {
            framework_css: FrameworkCss::Components,
            trim_css: true,
            ..PipelineOptions::default()
        },
    );
    assert!(html.contains("[data-ogsc] .container,"), "{html}");
    assert!(!html.contains("table.card"), "{html}");
}

// --- Right to left ---

const RTL: &[(&str, &str)] = &[("global-text-direction", "rtl")];

fn whole_email(variables: &[(&str, &str)]) -> PipelineOptions {
    PipelineOptions {
        variables: variables
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        ..PipelineOptions::default()
    }
}

#[test]
fn the_direction_is_listed_with_what_it_does() {
    let variable = variable("global-text-direction");
    assert_eq!(variable.group, "Global");
    assert_eq!(variable.default, "ltr");
    assert!(variable.description.is_some());
}

#[test]
fn left_to_right_is_the_default_and_adds_nothing() {
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let default = css(mode, &[]).unwrap();
        assert!(
            !default.contains("direction:"),
            "a default build sets a direction"
        );
        assert_eq!(
            default,
            css(mode, &[("global-text-direction", "ltr")]).unwrap()
        );
    }
}

#[test]
fn a_direction_that_is_not_one_of_the_two_is_refused() {
    let error = css(FrameworkCss::Full, &[("global-text-direction", "up")]).unwrap_err();
    assert!(error.contains("ltr") && error.contains("rtl"), "{error}");
}

#[test]
fn right_to_left_starts_a_row_on_the_right() {
    // The first column is the one on the right, so the outer gutter is
    // on its right and the gap to the next column on its left.
    let html = build(TWO_COLUMNS, whole_email(RTL));
    let first = style_of(&html, "small-12 large-6 columns first");
    assert!(first.contains("padding-right:16px"), "{first}");
    assert!(first.contains("padding-left:8px"), "{first}");
    let last = style_of(&html, "small-12 large-6 columns last");
    assert!(last.contains("padding-right:8px"), "{last}");
    assert!(last.contains("padding-left:16px"), "{last}");
}

#[test]
fn right_to_left_in_a_layout_that_is_not_inky_s_has_no_gutter_on_its_outside() {
    let html = build(TWO_COLUMNS, components(RTL));
    let first = style_of(&html, "small-12 large-6 columns first");
    assert!(first.contains("padding-right:0"), "{first}");
    assert!(first.contains("padding-left:8px"), "{first}");
    let last = style_of(&html, "small-12 large-6 columns last");
    assert!(last.contains("padding-right:8px"), "{last}");
    assert!(last.contains("padding-left:0"), "{last}");
    // On a phone, side by side.
    let css = css(FrameworkCss::Components, RTL).unwrap();
    for rule in [
        "td.columns.first,td.column.first,th.columns.first,th.column.first{padding-right:0!important}",
        "td.columns.last,td.column.last,th.columns.last,th.column.last{padding-left:0!important}",
    ] {
        assert!(css.contains(rule), "{rule}");
    }
}

#[test]
fn right_to_left_lays_the_columns_out_from_the_right() {
    // A mail client can take the `dir` attribute off a table, so the
    // tables of the grid say their direction in their style.
    for options in [whole_email(RTL), components(RTL)] {
        let html = build(TWO_COLUMNS, options);
        let row = style_of(&html, "row");
        assert!(row.contains("direction:rtl"), "{row}");
    }
    let page = css(FrameworkCss::Full, RTL).unwrap();
    assert!(
        page.contains("body,table.body{direction:rtl}"),
        "no direction for the page"
    );
    // The components-only stylesheet leaves the page alone.
    let parts = css(FrameworkCss::Components, RTL).unwrap();
    assert!(!parts.contains("body,table.body{direction:rtl}"));
}

#[test]
fn right_to_left_text_starts_on_the_right() {
    let html = build(
        r#"<!doctype html><html><head><title>t</title></head><body><container><row><column><h1 class="title">Title</h1><p class="text">Text</p></column></row></container></body></html>"#,
        whole_email(RTL),
    );
    for class in ["title", "text"] {
        let style = style_of(&html, class);
        assert!(style.contains("text-align:right"), "{class}: {style}");
        assert!(!style.contains("text-align:left"), "{class}: {style}");
    }
}

#[test]
fn right_to_left_keeps_the_classes_that_name_a_side() {
    let css = css(FrameworkCss::Full, RTL).unwrap();
    assert!(css.contains(".text-left{text-align:left}"), "text-left");
    assert!(css.contains(".text-right{text-align:right}"), "text-right");
    assert!(
        css.contains("img.float-left{float:left;text-align:left}"),
        "float-left"
    );
}

#[test]
fn right_to_left_offsets_push_from_the_right() {
    let ltr = css(FrameworkCss::Full, &[]).unwrap();
    let rtl = css(FrameworkCss::Full, RTL).unwrap();
    let offset = "th.large-offset-1,th.large-offset-1.first,th.large-offset-1.last{padding-";
    assert!(ltr.contains(&format!("{offset}left:")), "ltr");
    assert!(rtl.contains(&format!("{offset}right:")), "rtl");
    assert!(!rtl.contains(&format!("{offset}left:")), "rtl");
    // On a phone.
    assert!(ltr.contains("th.small-offset-1{margin-left:"), "ltr phone");
    assert!(rtl.contains("th.small-offset-1{margin-right:"), "rtl phone");
}

#[test]
fn right_to_left_turns_the_menu_around() {
    let ltr = css(FrameworkCss::Full, &[]).unwrap();
    let rtl = css(FrameworkCss::Full, RTL).unwrap();
    // The first item is the one on the right: it has no space on its
    // right, so the menu lines up with what is around it.
    assert!(
        ltr.contains(".menu:not(.float-center) .menu-item:first-child{padding-left:0!important}")
    );
    assert!(
        rtl.contains(".menu:not(.float-center) .menu-item:first-child{padding-right:0!important}")
    );
    assert!(
        rtl.contains(".menu:not(.float-center) .menu-item:last-child{padding-left:0!important}")
    );
}

#[test]
fn right_to_left_puts_the_rule_of_a_quote_on_the_right() {
    let html = build(
        r##"<!doctype html><html><head><title>t</title></head><body><blockquote color="#ff0000"><p>Quote</p></blockquote></body></html>"##,
        whole_email(RTL),
    );
    let style = style_of(&html, "blockquote");
    assert!(style.contains("border-right:4px solid"), "{style}");
    assert!(!style.contains("border-left"), "{style}");
    // The color the author gave is the color of the rule on either side.
    assert!(style.contains("border-color:#ff0000"), "{style}");
}

// --- A padding of more than one value ---

fn with_variables(html: &str, variables: &[(&str, &str)]) -> String {
    build(
        html,
        PipelineOptions {
            variables: variables
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            ..PipelineOptions::default()
        },
    )
}

fn has_all(style: &str, declarations: &[&str]) -> bool {
    let found: Vec<&str> = style.split(';').map(str::trim).collect();
    declarations.iter().all(|d| found.contains(d))
}

#[test]
fn a_callout_keeps_its_default_padding_on_each_side() {
    let html = with_variables("<callout>Hi</callout>", &[]);
    let style = style_of(&html, "callout-inner");
    assert!(
        has_all(
            style,
            &[
                "padding-top:10px",
                "padding-right:10px",
                "padding-bottom:10px",
                "padding-left:10px"
            ]
        ),
        "{style}"
    );
}

#[test]
fn a_callout_padding_of_two_values_is_vertical_and_horizontal() {
    let html = with_variables("<callout>Hi</callout>", &[("callout-padding", "14px 16px")]);
    let style = style_of(&html, "callout-inner");
    assert!(
        has_all(
            style,
            &[
                "padding-top:14px",
                "padding-right:16px",
                "padding-bottom:14px",
                "padding-left:16px"
            ]
        ),
        "{style}"
    );
}

#[test]
fn a_callout_padding_of_three_and_four_values_goes_to_the_sides_as_in_css() {
    let html = with_variables(
        "<callout>Hi</callout>",
        &[("callout-padding", "1px 2px 3px")],
    );
    let style = style_of(&html, "callout-inner");
    assert!(
        has_all(
            style,
            &[
                "padding-top:1px",
                "padding-right:2px",
                "padding-bottom:3px",
                "padding-left:2px"
            ]
        ),
        "{style}"
    );
    let html = with_variables(
        "<callout>Hi</callout>",
        &[("callout-padding", "1px 2px 3px 4px")],
    );
    let style = style_of(&html, "callout-inner");
    assert!(
        has_all(
            style,
            &[
                "padding-top:1px",
                "padding-right:2px",
                "padding-bottom:3px",
                "padding-left:4px"
            ]
        ),
        "{style}"
    );
}

#[test]
fn a_menu_item_padding_of_two_values_is_vertical_and_horizontal() {
    let css = css(FrameworkCss::Full, &[("menu-item-padding", "4px 12px")]).unwrap();
    assert!(!css.contains(":4px 12px"), "a side got both values");
    // The right side of an item is the gutter to the next one.
    assert!(
        css.contains(
            "th.menu-item{padding-top:4px;padding-right:10px;padding-bottom:4px;padding-left:12px}"
        ),
        "the sides of a menu item are not 4px, 10px, 4px and 12px"
    );
}

// --- Round corners on a callout ---

#[test]
fn a_callout_is_square_by_default() {
    let html = with_variables("<callout>Hi</callout>", &[]);
    assert!(!style_of(&html, "callout-inner").contains("border-radius"));
    assert!(!style_of(&html, "callout").contains("border-collapse:separate"));
}

#[test]
fn a_callout_gets_round_corners_through_a_variable() {
    let html = with_variables("<callout>Hi</callout>", &[("callout-radius", "6px")]);
    let cell = style_of(&html, "callout-inner");
    assert!(cell.contains("border-radius:6px"), "{cell}");
    // The border of a cell has square corners in a table with collapsed
    // borders.
    let table = style_of(&html, "callout");
    assert!(table.contains("border-collapse:separate"), "{table}");
    assert!(!table.contains("border-collapse:collapse"), "{table}");
}

// --- A text alignment class on a column ---

/// The inline style of the cell that holds the content of the first column.
fn column_content_style(html: &str) -> &str {
    let outer = html.find("columns first last\"").expect("a column");
    let table = outer
        + html[outer..]
            .find("<table")
            .expect("the table of the column");
    let cell = table + html[table..].find("<th").expect("the cell of the column");
    let tag = &html[cell..cell + html[cell..].find('>').unwrap()];
    let start = tag.find("style=\"").expect("a style") + 7;
    &tag[start..start + tag[start..].find('"').unwrap()]
}

#[test]
fn the_text_of_a_column_is_left_by_default() {
    let html = with_variables("<row><column>Pro</column></row>", &[]);
    let style = column_content_style(&html);
    assert!(style.contains("text-align:left"), "{style}");
    assert!(
        !style.contains("width:"),
        "this is not the cell of the content: {style}"
    );
}

#[test]
fn a_text_alignment_class_on_a_column_aligns_its_text() {
    for (class, align) in [
        ("text-right", "text-align:right"),
        ("text-center", "text-align:center"),
    ] {
        for mode in [FrameworkCss::Full, FrameworkCss::Components] {
            let html = build(
                &format!(r#"<row><column class="{class}">Pro</column></row>"#),
                PipelineOptions {
                    framework_css: mode,
                    ..PipelineOptions::default()
                },
            );
            let style = column_content_style(&html);
            assert!(style.contains(align), "{class}: {style}");
        }
    }
}

#[test]
fn a_small_text_alignment_class_on_a_column_reaches_its_text() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    assert!(
        css.contains("th.columns.small-text-center>table>tbody>tr>th{text-align:center!important}"),
        "no rule for the cell of a column with small-text-center"
    );
}

// --- <code-box> ---

#[test]
fn a_code_box_gets_its_look_from_the_stylesheet() {
    let html = with_variables("<code-box>482 913</code-box>", &[]);
    let style = style_of(&html, "code-box-inner");
    for declaration in [
        "font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace",
        "font-size:24px",
        "font-weight:bold",
        "letter-spacing:2px",
        "padding:16px",
        "border-radius:3px",
        // A code that is too long breaks after a hyphen of its own when it
        // has one, inside a group when it has none, and never gets a hyphen.
        "overflow-wrap:anywhere",
        "word-break:break-word",
        "hyphens:none",
        "-webkit-hyphens:none",
    ] {
        assert!(style.contains(declaration), "{declaration}: {style}");
    }
    assert!(!style.contains("hyphens:auto"), "{style}");
    assert!(!style.contains("break-all"), "{style}");
}

#[test]
fn a_small_code_box_is_for_a_long_value_to_copy() {
    let html = with_variables(
        r#"<code-box size="sm">TCMS-7F2A-91C4-D0E8-5B36</code-box>"#,
        &[],
    );
    let style = style_of(&html, "code-box-inner small");
    assert!(
        has_all(
            style,
            &["font-size:16px", "font-weight:normal", "letter-spacing:0"]
        ),
        "{style}"
    );
    assert!(!style.contains("font-size:24px"), "{style}");
}

#[test]
fn a_small_code_box_fills_its_lines() {
    // A value to copy is not read: "tcms-verify=" and 40 characters would
    // break after its one hyphen and leave "tcms-" alone on the first line.
    let html = with_variables(
        r#"<code-box size="sm">tcms-verify=9f8a7b6c</code-box>"#,
        &[],
    );
    let style = style_of(&html, "code-box-inner small");
    assert!(style.contains("word-break:break-all"), "{style}");
    assert!(!style.contains("word-break:break-word"), "{style}");
    assert!(style.contains("hyphens:none"), "{style}");
}

#[test]
fn the_look_of_a_small_code_box_follows_its_variables() {
    let html = with_variables(
        r#"<code-box size="sm">A1</code-box>"#,
        &[
            ("code-box-small-font-size", "18px"),
            ("code-box-small-font-weight", "bold"),
            ("code-box-small-letter-spacing", "1px"),
        ],
    );
    let style = style_of(&html, "code-box-inner small");
    assert!(
        has_all(
            style,
            &["font-size:18px", "font-weight:bold", "letter-spacing:1px"]
        ),
        "{style}"
    );
}

#[test]
fn a_code_box_stays_centered_under_the_rules_for_table_cells() {
    let html = with_variables("<code-box>482 913</code-box>", &[]);
    let style = style_of(&html, "code-box-inner");
    assert!(
        style.ends_with("text-align: center;") || style.ends_with("text-align:center"),
        "{style}"
    );
    let left = with_variables(r#"<code-box align="left">482 913</code-box>"#, &[]);
    let style = style_of(&left, "code-box-inner");
    assert!(!style.contains("text-align:center"), "{style}");
}

#[test]
fn the_background_of_a_code_box_is_a_tint_of_its_theme_color() {
    let plain = with_variables("<code-box>A1</code-box>", &[]);
    let themed = with_variables("<code-box>A1</code-box>", &[("primary-color", "#00aa00")]);
    let success = with_variables(r#"<code-box color="success">A1</code-box>"#, &[]);
    let background = |html: &str, class: &str| {
        style_of(html, class)
            .split(';')
            .find(|d| d.starts_with("background:"))
            .unwrap_or_else(|| panic!("no background: {html}"))
            .to_string()
    };
    let plain = background(&plain, "code-box-inner");
    assert_ne!(plain, background(&themed, "code-box-inner"));
    assert_ne!(plain, background(&success, "code-box-inner success"));
}

#[test]
fn the_round_corners_of_a_code_box_are_not_lost_to_collapsed_borders() {
    let html = with_variables("<code-box>A1</code-box>", &[]);
    let table = style_of(&html, "code-box");
    assert!(table.contains("border-collapse:separate"), "{table}");
    assert!(!table.contains("border-collapse:collapse"), "{table}");
}

#[test]
fn a_built_code_box_keeps_the_height_of_its_space() {
    let html = with_variables("<code-box>A1</code-box>", &[]);
    let style = style_of(&html, "code-box-space");
    for declaration in ["font-size:16px", "line-height:16px"] {
        assert!(style.contains(declaration), "{declaration}: {style}");
    }
    assert!(!style.contains("letter-spacing:2px"), "{style}");
}

#[test]
fn the_look_of_a_code_box_follows_its_variables() {
    let html = with_variables(
        "<code-box>A1</code-box>",
        &[
            ("code-box-font-size", "32px"),
            ("code-box-letter-spacing", "6px"),
            ("code-box-border", "1px dashed #777777"),
        ],
    );
    let style = style_of(&html, "code-box-inner");
    for declaration in [
        "font-size:32px",
        "letter-spacing:6px",
        "border:1px dashed #777",
    ] {
        assert!(style.contains(declaration), "{declaration}: {style}");
    }
}

#[test]
fn the_components_stylesheet_has_the_code_box() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    assert!(
        css.contains("td.code-box-inner{"),
        "no rule for the code box"
    );
}

#[test]
fn a_code_box_goes_dark_with_text_that_can_be_read() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    let rules = dark_rules(&css);
    assert!(a_rule_sets(
        rules,
        "td.code-box-inner",
        "color:#f0f0f0!important"
    ));
    assert!(rules.contains("td.code-box-inner.success{background-color:"));
}

// --- <data-table> ---

const ORDER: &str = r##"<container><row><column><data-table striped>
<thead><tr><th class="head">Item</th><th class="head-price text-right">Price</th></tr></thead>
<tbody>
<tr><td class="first">Widget</td><td class="first-price text-right">$4</td></tr>
<tr><td class="second">Gadget <button class="pay" href="https://example.com/">Pay</button></td><td>$9</td></tr>
</tbody>
</data-table></column></row></container>"##;

#[test]
fn a_data_table_gets_its_look_from_the_stylesheet() {
    let html = with_variables(ORDER, &[]);
    let cell = style_of(&html, "first");
    assert!(
        has_all(
            cell,
            &["padding:8px 12px", "border-bottom:1px solid #e0e0e0"]
        ),
        "{cell}"
    );
    let head = style_of(&html, "head");
    assert!(
        has_all(
            head,
            &[
                "padding:8px 12px",
                "border-bottom:1px solid #e0e0e0",
                "font-weight:bold",
                "background:#f3f3f3"
            ]
        ),
        "{head}"
    );
    let table = style_of(&html, "data-table striped");
    assert!(has_all(table, &["width:100%"]), "{table}");
}

#[test]
fn the_look_of_a_data_table_follows_its_variables() {
    let html = with_variables(
        ORDER,
        &[
            ("data-table-padding", "4px 6px"),
            ("data-table-border", "2px dotted #123456"),
            ("data-table-header-background", "#ffeecd"),
            ("data-table-header-font-weight", "normal"),
        ],
    );
    let head = style_of(&html, "head");
    assert!(
        has_all(
            head,
            &[
                "padding:4px 6px",
                "border-bottom:2px dotted #123456",
                "font-weight:normal",
                "background:#ffeecd"
            ]
        ),
        "{head}"
    );
}

#[test]
fn every_second_row_of_a_striped_data_table_has_a_background() {
    let html = with_variables(ORDER, &[("data-table-stripe-background", "#fafafa")]);
    assert!(!style_of(&html, "first").contains("background"));
    assert!(
        style_of(&html, "second").contains("background:#fafafa"),
        "{}",
        style_of(&html, "second")
    );
    // Without `striped` no row has one.
    let plain = with_variables(&ORDER.replace(" striped", ""), &[]);
    assert!(!style_of(&plain, "second").contains("background"));
}

#[test]
fn a_cell_of_a_data_table_takes_an_alignment_class() {
    let html = with_variables(ORDER, &[]);
    for class in ["head-price text-right", "first-price text-right"] {
        let style = style_of(&html, class);
        assert!(style.contains("text-align:right"), "{class}: {style}");
        assert!(!style.contains("text-align:left"), "{class}: {style}");
    }
    // A header cell starts on the left, as the other cells do.
    assert!(style_of(&html, "head").contains("text-align:left"));
}

#[test]
fn a_component_in_a_data_table_keeps_its_own_look() {
    // The cells of a button are not cells of the data table.
    let html = with_variables(ORDER, &[]);
    let at = html.find(r#"class="button pay""#).expect("a button");
    let button = &html[at..at
        + html[at..]
            .find("</table></td></tr></tbody></table>")
            .unwrap()];
    assert!(
        !button.contains("border-bottom:1px solid #e0e0e0"),
        "{button}"
    );
    assert!(!button.contains("padding:8px 12px"), "{button}");
}

#[test]
fn the_components_stylesheet_has_the_data_table() {
    let css = css(FrameworkCss::Components, &[]).unwrap();
    assert!(
        css.contains("table.data-table"),
        "no rule for table.data-table"
    );
}

#[test]
fn a_data_table_has_dark_rules() {
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let css = css(mode, &[]).unwrap();
        let dark = dark_rules(&css);
        assert!(
            a_rule_sets(
                dark,
                "table.data-table>*>tr>td",
                "border-bottom-color:#444!important"
            ),
            "{dark}"
        );
        assert!(
            a_rule_sets(
                dark,
                "table.data-table>thead>tr>th",
                "background-color:#3a3a3a!important"
            ),
            "{dark}"
        );
    }
    // Without the page styles, a header that goes dark sets its own text.
    let css = css(FrameworkCss::Components, &[]).unwrap();
    assert!(a_rule_sets(
        dark_rules(&css),
        "table.data-table>thead>tr>th",
        "color:#f0f0f0!important"
    ));
}

// --- <h-line> and the old `$hr-*` variables ---

#[test]
fn the_v1_line_has_one_line() {
    // Two rules styled `table.h-line`: the rule of the divider, and an old
    // rule that drew a second line from `$hr-border`.
    let html = with_variables(
        "<container><row><column><h-line></h-line></column></row></container>",
        &[],
    );
    let at = html.find(r#"class="h-line""#).expect("an h-line");
    let table = &html[at..at + html[at..].find("</table>").unwrap()];
    assert!(table.contains("border-top:1px solid #cacaca"), "{table}");
    assert!(!table.contains("border-bottom"), "{table}");
    assert!(!table.contains("padding-top:20px"), "{table}");
    assert!(!table.contains("width:580px"), "{table}");
}

#[test]
fn the_variables_of_the_old_horizontal_rule_are_gone() {
    let names = scss::variable_names();
    for name in ["hr-width", "hr-border", "hr-margin", "hr-align"] {
        assert!(!names.contains(&name), "{name} styles nothing");
    }
    assert!(names.contains(&"divider-border"));
    let css = css(FrameworkCss::Full, &[]).unwrap();
    assert!(!css.contains("table.hr"), "nothing writes the class hr");
}

// --- The five colors of the theme ---

const THEME_COLORS: [&str; 5] = ["primary", "secondary", "success", "warning", "alert"];

/// The declarations of the dark rule for a callout with the given color.
fn dark_callout_rule<'a>(css: &'a str, color: &str) -> &'a str {
    let dark = &css[css.find("prefers-color-scheme").expect("dark rules")..];
    let selector = format!("th.callout-inner.{color}");
    let at = dark
        .find(&selector)
        .unwrap_or_else(|| panic!("no dark rule for {selector}"));
    let open = at + dark[at..].find('{').unwrap();
    &dark[open..open + dark[open..].find('}').unwrap()]
}

#[test]
fn the_text_of_a_button_of_every_theme_color_can_be_read() {
    for color in THEME_COLORS {
        let html = build(
            &format!(
                r#"<container><row><column><button href="https://example.com" color="{color}">Go</button></column></row></container>"#
            ),
            PipelineOptions::default(),
        );
        let findings = inky_core::validate::check_low_contrast(&html);
        assert!(
            findings.is_empty(),
            "{color}: {:?}",
            findings.iter().map(|d| &d.message).collect::<Vec<_>>()
        );
    }
}

#[test]
fn the_border_of_a_callout_with_a_color_is_the_color() {
    let html = build(
        r#"<container><callout color="success">Done</callout></container>"#,
        PipelineOptions::default(),
    );
    let style = style_of(&html, "callout-inner success");
    assert!(style.contains("border:1px solid #1b7e2a"), "{style}");
}

#[test]
fn a_dark_theme_color_does_not_give_a_black_box_in_dark_mode() {
    // The dark background was the color made 30% darker, which is black
    // for a color that is dark already.
    let default = css(FrameworkCss::Full, &[]).unwrap().to_lowercase();
    let mut seen = Vec::new();
    for color in THEME_COLORS {
        let rule = dark_callout_rule(&default, color);
        assert!(
            !rule.contains("#000") && !rule.contains("black"),
            "{color}: {rule}"
        );
        assert!(
            !seen.contains(&rule),
            "{color} has the tint of another color"
        );
        seen.push(rule);
    }

    let darkest = css(FrameworkCss::Full, &[("success-color", "#031a05")])
        .unwrap()
        .to_lowercase();
    let rule = dark_callout_rule(&darkest, "success");
    assert!(!rule.contains("#000") && !rule.contains("black"), "{rule}");
}

// --- A long word, the width of an image, `transparent` ---

/// The rules of the stylesheet for a small screen.
fn small_screen_rules(css: &str) -> &str {
    let start = css
        .find("@media only screen and (max-width:")
        .expect("the rules for a small screen");
    &css[start..]
}

/// The declarations of the first rule with the given selector.
fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let open = format!("{selector}{{");
    let start = css
        .find(&open)
        .unwrap_or_else(|| panic!("no rule {selector}"))
        + open.len();
    &css[start..start + css[start..].find('}').unwrap()]
}

#[test]
fn a_long_word_breaks_where_a_cell_has_the_whole_width() {
    // A cell of a table grows to hold its longest word, so a long address
    // made the whole email wider.
    for mode in [FrameworkCss::Full, FrameworkCss::Components] {
        let css = css(mode, &[]).unwrap();
        let small = small_screen_rules(&css);
        let large = &css[..css.len() - small.len()];

        // The cell of a container has the whole width, on every screen.
        // What is in it inherits the rule.
        assert_eq!(rule(large, "td.container-inner"), "word-break:break-word");
        // Cells that share the width keep their words whole: a cell that
        // may break anywhere breaks "Amount" to make room for its neighbor.
        assert_eq!(
            rule(large, "table.data-table,table.menu,table.social"),
            "word-break:normal"
        );
        for share in 1..12 {
            let columns = rule(large, &format!("td.large-{share},th.large-{share}"));
            assert!(columns.ends_with("word-break:normal"), "{columns}");
        }
        assert!(!rule(large, "td.large-12,th.large-12").contains("word-break"));

        // On a small screen the width of a column is the one of its `sm`.
        assert!(
            rule(small, "td.small-12,th.small-12").contains("word-break:break-word!important"),
            "{small}"
        );
        for share in 1..12 {
            let columns = rule(small, &format!("td.small-{share},th.small-{share}"));
            assert!(columns.contains("word-break:normal!important"), "{columns}");
        }

        // `overflow-wrap: anywhere` on every cell is what breaks plain
        // words: it is only on the code box.
        assert!(
            rule(large, "td,th").starts_with("word-wrap:break-word;"),
            "{}",
            rule(large, "td,th")
        );
        assert!(!rule(large, "td,th").contains("word-break"));
    }
}

#[test]
fn a_built_email_has_the_rule_for_long_words_on_its_cells() {
    let html = build(
        r#"<container><row><column lg="12"><p>Whole</p></column></row><row><column lg="6"><p>Half</p></column><column lg="6"><data-table><tr><td>Cell</td></tr></data-table></column></row></container>"#,
        PipelineOptions::default(),
    );
    assert!(
        style_of(&html, "container-inner").contains("word-break:break-word"),
        "{html}"
    );
    assert!(
        style_of(&html, "small-12 large-6 columns first").contains("word-break:normal"),
        "{html}"
    );
    assert!(
        !style_of(&html, "small-12 large-12 columns first last").contains("word-break"),
        "{html}"
    );
    assert!(
        style_of(&html, "data-table").contains("word-break:normal"),
        "{html}"
    );
}

#[test]
fn the_width_attribute_of_an_image_is_its_width_in_every_mail_client() {
    // A width in the stylesheet wins over the attribute. With `width: auto`
    // an image was the size of its file everywhere but in Outlook for
    // Windows, which reads the attribute.
    let html = build(
        r#"<container><row><column><img class="logo" src="https://example.com/logo.png" alt="Example" width="36" height="36"></column></row></container>"#,
        PipelineOptions::default(),
    );
    let style = style_of(&html, "logo");
    assert!(!style.contains("width:auto"), "{style}");
    assert!(style.contains("max-width:100%"), "{style}");
    assert!(style.contains("height:auto"), "{style}");
    assert!(html.contains(r#"width="36""#), "{html}");

    let css = css(FrameworkCss::Full, &[]).unwrap();
    assert!(
        !rule(&css, "img").contains("width:auto"),
        "{}",
        rule(&css, "img")
    );
    assert_eq!(
        rule(small_screen_rules(&css), "table.body img"),
        "height:auto"
    );
}

#[test]
fn transparent_is_written_as_the_keyword() {
    // The Sass compiler writes `transparent` as `rgba(0,0,0,0)`, and
    // Outlook for Windows does not read `rgba()`.
    let css = css(
        FrameworkCss::Full,
        &[("container-background", "transparent")],
    )
    .unwrap();
    assert!(!css.contains("rgba(0,0,0,0)"), "{css}");
    assert!(
        rule(&css, "table.container").contains("background:transparent"),
        "{}",
        rule(&css, "table.container")
    );
    let default = self::css(FrameworkCss::Full, &[]).unwrap();
    assert!(!default.contains("rgba(0,0,0,0)"));
}
