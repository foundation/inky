use super::helpers::{build_classes, pixels, space_row};
use super::El;

/// <h-line> (v1 compat)
pub fn make_h_line(el: &El) -> String {
    let classes = build_classes("h-line", el);
    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0" class="{}" aria-hidden="true"><tbody><tr><th>&nbsp;</th></tr></tbody></table>"#,
        classes
    )
}

/// The space above and below the line of a divider, in pixels, when the
/// `spacing` attribute does not give one.
const SPACING: u32 = 20;

/// The row of the line. Without a stylesheet it would be as high as a line
/// of text, so the cell says that it has no height. The line itself is a
/// border from the stylesheet.
const LINE: &str = r#"<tr><th style="font-size:0;line-height:0;">&nbsp;</th></tr>"#;

/// <divider> (v2)
pub fn make_divider(el: &El) -> String {
    let classes = build_classes("divider", el);
    let space = space_row("divider-space", pixels(el, "spacing", SPACING));
    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0" width="100%" class="{classes}" aria-hidden="true"><tbody>{space}{LINE}{space}</tbody></table>"#
    )
}
