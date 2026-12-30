//! Blockquote, alert, card and badge carry classes, not a look. The look
//! comes from the stylesheet, so a theme can change it. An attribute that
//! sets a color is the one thing written inline.

use inky_core::Inky;

fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

const QUOTE_OPEN: &str = r#"<table role="presentation" class="blockquote" width="100%" cellpadding="0" cellspacing="0">"#;

/// The table says its width, so that a line from a stylesheet that is not
/// Inky's is as wide as the place it is in.
const DIVIDER_OPEN: &str = r#"<table role="presentation" cellpadding="0" cellspacing="0" width="100%" class="divider" aria-hidden="true"><tbody>"#;

/// The row of the line. Without a stylesheet it would be as high as a line
/// of text, so it says that it has no height.
const DIVIDER_LINE: &str = r#"<tr><th style="font-size:0;line-height:0;">&nbsp;</th></tr>"#;

/// The divider's row of space, as `<spacer>` writes its own.
fn divider_space(height: u32) -> String {
    format!(
        r#"<tr><td class="divider-space" height="{height}" style="font-size:{height}px;line-height:{height}px;">&nbsp;</td></tr>"#
    )
}

#[test]
fn a_divider_has_a_row_of_space_above_and_below_its_line() {
    // The height is written on the cell, as for a spacer, so the space is
    // the same with any stylesheet and with none. A margin on a table
    // cell does nothing, and a margin on a table is not kept by every
    // mail client.
    let space = divider_space(20);
    assert_eq!(
        transform("<divider></divider>"),
        format!("{DIVIDER_OPEN}{space}{DIVIDER_LINE}{space}</tbody></table>")
    );
}

#[test]
fn the_space_of_a_divider_is_an_attribute() {
    let space = divider_space(8);
    assert_eq!(
        transform(r#"<divider spacing="8"></divider>"#),
        format!("{DIVIDER_OPEN}{space}{DIVIDER_LINE}{space}</tbody></table>")
    );
}

#[test]
fn a_divider_without_space_is_the_line_alone() {
    for source in [
        r#"<divider spacing="0"></divider>"#,
        r#"<divider spacing="0px"></divider>"#,
        r#"<divider spacing=" 0 "></divider>"#,
    ] {
        assert_eq!(
            transform(source),
            format!("{DIVIDER_OPEN}{DIVIDER_LINE}</tbody></table>"),
            "{source}"
        );
    }
}

#[test]
fn the_space_of_a_divider_cannot_add_markup_or_a_declaration() {
    let html = transform(r#"<divider spacing="8;color:red&quot;><b>x"></divider>"#);
    assert!(!html.contains("color:red"), "{html}");
    assert!(!html.contains("<b>"), "{html}");
}

#[test]
fn the_v1_line_keeps_its_one_row() {
    assert_eq!(
        transform("<h-line></h-line>"),
        r#"<table role="presentation" cellpadding="0" cellspacing="0" class="h-line" aria-hidden="true"><tbody><tr><th>&nbsp;</th></tr></tbody></table>"#
    );
}

#[test]
fn blockquote_has_no_inline_look() {
    assert_eq!(
        transform("<blockquote>Quoted</blockquote>"),
        format!(
            r#"{QUOTE_OPEN}<tbody><tr><td class="blockquote-inner">Quoted</td></tr></tbody></table>"#
        )
    );
}

#[test]
fn blockquote_author_is_shown_under_the_quote() {
    assert_eq!(
        transform(r#"<blockquote author="Ada">Quoted</blockquote>"#),
        format!(
            r#"{QUOTE_OPEN}<tbody><tr><td class="blockquote-inner">Quoted</td></tr><tr><td class="blockquote-cite">&mdash; Ada</td></tr></tbody></table>"#
        )
    );
}

#[test]
fn blockquote_cite_that_is_a_name_still_works_as_the_author() {
    assert_eq!(
        transform(r#"<blockquote cite="Ada">Quoted</blockquote>"#),
        transform(r#"<blockquote author="Ada">Quoted</blockquote>"#)
    );
}

#[test]
fn blockquote_cite_url_links_the_author() {
    let output = transform(
        r#"<blockquote author="Ada" cite="https://example.com/a?b=1&c=2">Quoted</blockquote>"#,
    );
    assert!(
        output.contains(
            r#"<td class="blockquote-cite">&mdash; <a href="https://example.com/a?b=1&amp;c=2">Ada</a></td>"#
        ),
        "{output}"
    );
}

#[test]
fn blockquote_cite_url_alone_is_shown_as_a_link() {
    let output = transform(r#"<blockquote cite="https://example.com/a">Quoted</blockquote>"#);
    assert!(
        output.contains(r#"&mdash; <a href="https://example.com/a">https://example.com/a</a>"#),
        "{output}"
    );
}

#[test]
fn blockquote_color_and_background_are_the_only_inline_styles() {
    let output =
        transform(r##"<blockquote color="#ff0000" background="#eeeeee">Quoted</blockquote>"##);
    assert!(
        output.contains(
            r##"class="blockquote has-background" width="100%" cellpadding="0" cellspacing="0" style="border-left-color: #ff0000; background-color: #eeeeee;">"##
        ),
        "{output}"
    );
}

#[test]
fn blockquote_keeps_the_author_attributes_off_the_table() {
    let output = transform(
        r##"<blockquote author="Ada" cite="https://example.com" color="#f00" background="#eee" data-x="q">Q</blockquote>"##,
    );
    let open = &output[..output.find('>').unwrap()];
    for attr in ["author=", "cite=", "color=", "background="] {
        assert!(!open.contains(attr), "{attr} left on the table: {open}");
    }
    assert!(open.contains(r#"data-x="q""#), "{open}");
}

#[test]
fn alert_has_no_inline_look() {
    assert_eq!(
        transform(r#"<alert type="success">Saved</alert>"#),
        r#"<table role="presentation" class="alert alert-success" width="100%" cellpadding="0" cellspacing="0"><tbody><tr><td class="alert-inner">Saved</td></tr></tbody></table>"#
    );
}

#[test]
fn alert_is_info_by_default() {
    assert!(transform("<alert>Note</alert>").contains(r#"class="alert alert-info""#));
}

#[test]
fn alert_color_is_written_inline() {
    let output = transform(r##"<alert color="#123456">Note</alert>"##);
    assert!(
        output
            .contains(r##"<td class="alert-inner" style="background-color: #123456;">Note</td>"##),
        "{output}"
    );
}

#[test]
fn badge_has_no_inline_look() {
    assert_eq!(
        transform("<badge>New</badge>"),
        r#"<span class="badge">New</span>"#
    );
}

#[test]
fn badge_colors_are_written_inline() {
    assert_eq!(
        transform(r##"<badge color="#e74c3c" text-color="#000000">New</badge>"##),
        r##"<span class="badge" style="background-color: #e74c3c; color: #000000;">New</span>"##
    );
    assert_eq!(
        transform(r##"<badge color="#e74c3c">New</badge>"##),
        r##"<span class="badge" style="background-color: #e74c3c;">New</span>"##
    );
}

#[test]
fn card_has_no_inline_look() {
    assert_eq!(
        transform(r#"<card title="Title" image="a.jpg">Body</card>"#),
        r#"<table role="presentation" class="card" width="100%" cellpadding="0" cellspacing="0"><tbody><tr><td class="card-image"><img src="a.jpg" alt="" width="100%" style="display: block; border: 0;"></td></tr><tr><td class="card-title">Title</td></tr><tr><td class="card-body">Body</td></tr></tbody></table>"#
    );
}

// --- every table holds up without a stylesheet ---

/// The opening tags of the tables in the HTML, those for Outlook in
/// conditional comments included.
fn tables(html: &str) -> Vec<&str> {
    html.match_indices("<table")
        .map(|(at, _)| &html[at..at + html[at..].find('>').unwrap() + 1])
        .collect()
}

#[test]
fn every_table_of_a_component_has_no_cell_padding_or_spacing_of_its_own() {
    use inky_core::config::OutputMode;
    for output_mode in [OutputMode::Table, OutputMode::Hybrid] {
        let config = inky_core::Config {
            output_mode,
            bulletproof_buttons: true,
            ..inky_core::Config::default()
        };
        let inky = inky_core::Inky::with_config(config.clone());
        for component in inky_core::catalog::components(&config) {
            let html = inky.transform(component.example);
            for table in tables(&html) {
                assert!(
                    table.contains(r#"cellpadding="0""#) && table.contains(r#"cellspacing="0""#),
                    "<{}> in {output_mode:?} mode writes {table}",
                    component.tag
                );
            }
        }
    }
    // The second table of a spacer that has a size for each screen.
    let html = inky_core::Inky::new().transform(r#"<spacer size-sm="10" size-lg="20"></spacer>"#);
    assert_eq!(tables(&html).len(), 2);
    for table in tables(&html) {
        assert!(
            table.contains(r#"cellpadding="0" cellspacing="0""#),
            "{table}"
        );
    }
}
