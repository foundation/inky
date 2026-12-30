use super::helpers::build_classes;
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

/// The `spacing` attribute as a number of pixels: `8` or `8px`. A value
/// that is not a whole number gives the default.
fn spacing(el: &El) -> u32 {
    el.css_attr("spacing")
        .and_then(|value| {
            let value = value.trim();
            value
                .strip_suffix("px")
                .unwrap_or(value)
                .trim()
                .parse()
                .ok()
        })
        .unwrap_or(SPACING)
}

/// A row of space above or below the line. The height is written on the
/// cell, as `<spacer>` does: mail clients keep the height of a row with
/// any stylesheet and with none, which is not so for a margin.
fn space(height: u32) -> String {
    if height == 0 {
        return String::new();
    }
    format!(
        r#"<tr><td class="divider-space" height="{height}" style="font-size:{height}px;line-height:{height}px;">&nbsp;</td></tr>"#
    )
}

/// The row of the line. Without a stylesheet it would be as high as a line
/// of text, so the cell says that it has no height. The line itself is a
/// border from the stylesheet.
const LINE: &str = r#"<tr><th style="font-size:0;line-height:0;">&nbsp;</th></tr>"#;

/// <divider> (v2)
pub fn make_divider(el: &El) -> String {
    let classes = build_classes("divider", el);
    let space = space(spacing(el));
    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0" width="100%" class="{classes}" aria-hidden="true"><tbody>{space}{LINE}{space}</tbody></table>"#
    )
}
