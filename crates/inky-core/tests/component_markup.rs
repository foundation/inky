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
fn the_v1_line_is_a_divider_with_its_v1_class() {
    // `<h-line>` had its space from a stylesheet rule that is gone. It
    // gets the rows of space of a divider, and keeps the class that a
    // stylesheet of the author may name.
    assert_eq!(
        transform("<h-line></h-line>"),
        transform("<divider></divider>").replace(r#"class="divider""#, r#"class="h-line""#)
    );
    assert_eq!(
        transform(r#"<h-line class="dotted" spacing="8"></h-line>"#),
        transform(r#"<divider class="dotted" spacing="8"></divider>"#)
            .replace(r#"class="divider dotted""#, r#"class="h-line dotted""#)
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
            r##"class="blockquote has-background" width="100%" cellpadding="0" cellspacing="0" style="border-color: #ff0000; background-color: #eeeeee;">"##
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

// --- <code-box> ---

const CODE_OPEN: &str = r#"<table role="presentation" class="code-box" width="100%" cellpadding="0" cellspacing="0"><tbody>"#;
const CODE_SPACE: &str = r#"<tr><td class="code-box-space" height="16" style="font-size:16px;line-height:16px;">&nbsp;</td></tr>"#;

#[test]
fn a_code_box_is_a_centered_cell_with_a_row_of_space_below_it() {
    assert_eq!(
        transform("<code-box>482 913</code-box>"),
        format!(
            r#"{CODE_OPEN}<tr><td class="code-box-inner" align="center" style="text-align: center;">482 913</td></tr>{CODE_SPACE}</tbody></table>"#
        )
    );
}

#[test]
fn a_code_box_can_be_aligned_to_a_side() {
    for side in ["left", "right"] {
        let output = transform(&format!(r#"<code-box align="{side}">A1B2</code-box>"#));
        assert!(
            output.contains(&format!(
                r#"<td class="code-box-inner" align="{side}" style="text-align: {side};">A1B2</td>"#
            )),
            "{output}"
        );
        assert!(!output.contains(r#" align="left" class"#), "{output}");
    }
}

#[test]
fn an_alignment_that_is_not_a_side_gives_a_centered_code_box() {
    let output = transform(r#"<code-box align="justify;color:red">A1B2</code-box>"#);
    assert!(
        output.contains(r#"align="center" style="text-align: center;""#),
        "{output}"
    );
    assert!(!output.contains("justify"), "{output}");
}

#[test]
fn the_color_of_a_code_box_is_a_class_on_its_cell() {
    let output = transform(r#"<code-box color="success">SAVE20</code-box>"#);
    assert!(
        output.contains(r#"<td class="code-box-inner success" align="center""#),
        "{output}"
    );
}

#[test]
fn the_space_below_a_code_box_follows_the_spacing_attribute() {
    let output = transform(r#"<code-box spacing="8">A1B2</code-box>"#);
    assert!(
        output.contains(
            r#"<td class="code-box-space" height="8" style="font-size:8px;line-height:8px;">"#
        ),
        "{output}"
    );
    let none = transform(r#"<code-box spacing="0">A1B2</code-box>"#);
    assert!(!none.contains("code-box-space"), "{none}");
    assert!(!none.contains(r#" spacing=""#), "{none}");
}

#[test]
fn a_code_box_keeps_the_class_and_the_other_attributes_of_the_author() {
    let output = transform(r#"<code-box class="license" id="key">A1B2</code-box>"#);
    assert!(output.contains(r#"class="code-box license""#), "{output}");
    assert!(output.contains(r#"id="key""#), "{output}");
}

#[test]
fn a_small_code_box_has_the_class_on_its_cell() {
    let output = transform(r#"<code-box size="small" color="success">A1B2</code-box>"#);
    assert!(
        output.contains(r#"<td class="code-box-inner success small" align="center""#),
        "{output}"
    );
    assert!(!output.contains(r#" size=""#), "{output}");
}

#[test]
fn a_size_that_a_code_box_does_not_have_is_left_out() {
    let output = transform(r#"<code-box size="huge">A1B2</code-box>"#);
    assert!(
        output.contains(r#"<td class="code-box-inner" align"#),
        "{output}"
    );
    assert!(!output.contains("huge"), "{output}");
}

#[test]
fn the_space_around_a_code_is_not_a_part_of_it() {
    // A reader who selects the box to copy the code would take the space too.
    let output = transform("<code-box>\n  TCMS-7F2A-91C4\n</code-box>");
    assert!(
        output.contains(r#"style="text-align: center;">TCMS-7F2A-91C4</td>"#),
        "{output}"
    );
}

// --- <page> ---

/// The page table around what `<center>` makes of the content.
fn page_table(attrs: &str, classes: &str, content: &str) -> String {
    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0"{attrs} class="{classes}"><tbody><tr><td class="center" align="center" valign="top">{}</td></tr></tbody></table>"#,
        transform(&format!("<center>{content}</center>"))
    )
}

#[test]
fn a_page_is_the_page_table_with_its_content_in_the_center() {
    // What an author wrote by hand in every layout: the table as wide as the
    // window, one cell, and `<center>` around the content.
    let content = "<container><row><column>Hi</column></row></container>";
    assert_eq!(
        transform(&format!("<page>{content}</page>")),
        page_table("", "body", content)
    );
}

#[test]
fn the_content_of_a_page_is_centered_as_inside_center() {
    let html = transform("<page><container>Hi</container><p>Text</p></page>");
    assert!(
        html.contains(r#"align="center" class="container float-center""#),
        "{html}"
    );
    assert!(
        html.contains(r#"<p align="center" class="float-center">Text</p>"#),
        "{html}"
    );
}

#[test]
fn a_page_keeps_its_class_and_its_other_attributes() {
    assert_eq!(
        transform(r#"<page class="dark" dir="rtl">Hi</page>"#),
        page_table(r#" dir="rtl""#, "body dark", "Hi")
    );
}

// --- <hr> ---

#[test]
fn a_plain_hr_is_a_divider() {
    // A mail body that comes from Markdown has `<hr>`, and its author
    // cannot write `<divider>`.
    let divider = transform("<divider></divider>");
    for hr in ["<hr>", "<hr/>", "<hr />", "<HR>"] {
        assert_eq!(
            transform(&format!("<p>Above</p>{hr}<p>Below</p>")),
            format!("<p>Above</p>{divider}<p>Below</p>"),
            "{hr}"
        );
    }
}

#[test]
fn an_hr_takes_the_attributes_of_a_divider() {
    assert_eq!(
        transform(r#"<hr class="soft" spacing="8">"#),
        transform(r#"<divider class="soft" spacing="8"></divider>"#)
    );
}

// --- <data-table> ---

const ROWS: &str = "<thead><tr><th>Item</th><th>Price</th></tr></thead><tbody><tr><td>Widget</td><td>$4</td></tr></tbody>";

/// The table of a `<data-table>`, without the space below it.
fn data_table(attrs: &str, classes: &str, rows: &str) -> String {
    format!(
        r#"<table width="100%" cellpadding="0" cellspacing="0"{attrs} class="{classes}">{rows}</table>"#
    )
}

/// The space below a data table: what `<spacer>` writes.
fn space_below(height: u32) -> String {
    transform(&format!(r#"<spacer height="{height}"></spacer>"#))
}

#[test]
fn a_data_table_keeps_its_rows_as_written() {
    // The rows and cells are HTML: a table is rows and cells, and Inky has
    // no other words for them.
    assert_eq!(
        transform(&format!("<data-table>{ROWS}</data-table>")),
        data_table("", "data-table", ROWS) + &space_below(16)
    );
}

#[test]
fn a_data_table_is_not_a_layout_table() {
    // A screen reader reads it as a table, with its header cells.
    let html = transform(&format!("<data-table>{ROWS}</data-table>"));
    let table = &html[..html.find('>').unwrap()];
    assert!(!table.contains("role="), "{table}");
}

#[test]
fn rows_with_no_tbody_get_one() {
    assert_eq!(
        transform("<data-table><tr><th>A</th></tr><tr><td>1</td></tr></data-table>"),
        data_table(
            "",
            "data-table",
            "<tbody><tr><th>A</th></tr><tr><td>1</td></tr></tbody>"
        ) + &space_below(16)
    );
}

#[test]
fn a_data_table_takes_stripes_a_class_and_other_attributes() {
    assert_eq!(
        transform(&format!(
            r#"<data-table striped class="orders" id="summary">{ROWS}</data-table>"#
        )),
        data_table(r#" id="summary""#, "data-table orders striped", ROWS) + &space_below(16)
    );
}

#[test]
fn the_space_below_a_data_table_is_an_attribute() {
    assert_eq!(
        transform(&format!(r#"<data-table spacing="32">{ROWS}</data-table>"#)),
        data_table("", "data-table", ROWS) + &space_below(32)
    );
    assert_eq!(
        transform(&format!(r#"<data-table spacing="0">{ROWS}</data-table>"#)),
        data_table("", "data-table", ROWS)
    );
}

#[test]
fn a_component_in_a_cell_of_a_data_table_is_transformed() {
    let html = transform(
        r#"<data-table><tr><td><button href="https://example.com/">Pay</button></td></tr></data-table>"#,
    );
    assert!(html.contains(r#"class="button""#), "{html}");
    assert!(!html.contains("<button"), "{html}");
}

#[test]
fn a_table_written_inside_a_data_table_is_the_data_table() {
    // An author who wraps a table of their own gets one table, not two.
    assert_eq!(
        transform(&format!(
            "<data-table>\n<table>{ROWS}</table>\n</data-table>"
        )),
        transform(&format!("<data-table>{ROWS}</data-table>"))
    );
}

#[test]
fn text_around_a_data_table_stays_where_it_is() {
    let html = transform(&format!(
        "<p>Above</p><data-table spacing=\"0\">{ROWS}</data-table><p>Below</p>"
    ));
    assert_eq!(
        html,
        format!(
            "<p>Above</p>{}<p>Below</p>",
            data_table("", "data-table", ROWS)
        )
    );
}

#[test]
fn what_is_not_a_row_of_a_data_table_goes_before_it() {
    // A browser moves text that is between the rows of a table to the
    // place before the table. Nothing the author wrote is lost.
    assert_eq!(
        transform(r#"<data-table spacing="0">Prices<tr><td>1</td></tr></data-table>"#),
        format!(
            "Prices{}",
            data_table("", "data-table", "<tbody><tr><td>1</td></tr></tbody>")
        )
    );
}

#[test]
fn an_empty_data_table_does_not_take_what_comes_after_it() {
    let html = transform(&format!(
        r#"<data-table spacing="0" /><p>Between</p><data-table spacing="0">{ROWS}</data-table>"#
    ));
    assert_eq!(
        html,
        format!(
            "{}<p>Between</p>{}",
            data_table("", "data-table", ""),
            data_table("", "data-table", ROWS)
        )
    );
}
