use super::helpers::{build_classes, pixels, space_table};
use super::El;

/// The space below the table, in pixels, when the `spacing` attribute does
/// not give one.
const SPACING: u32 = 16;

/// `<data-table>`: a table that is a table, such as the lines of an order
/// or a list of records. The author writes the rows and cells as HTML.
///
/// The look comes from the stylesheet (`$data-table-*` variables): padding
/// in the cells, a line under each row, a background for the header and,
/// with `striped`, for every second row.
///
/// The table has no `role="presentation"`: a screen reader reads it as a
/// table, with its header cells.
///
/// The engine gives the rows as `el.inner()`, without the `<table>` tag
/// that keeps them through the HTML parser.
pub fn make_data_table(el: &El) -> String {
    let attrs = el.attrs();
    let rows = el.inner();
    let mut classes = build_classes("data-table", el);
    if el.has_attr("striped") {
        classes.push_str(" striped");
    }
    let space = space_table(pixels(el, "spacing", SPACING));

    format!(
        r#"<table width="100%" cellpadding="0" cellspacing="0"{attrs} class="{classes}">{rows}</table>{space}"#
    )
}
