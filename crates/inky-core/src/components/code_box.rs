use super::helpers::{build_classes, pixels, space_row};
use super::El;

/// The space below the box, in pixels, when the `spacing` attribute does
/// not give one.
const SPACING: u32 = 16;

/// The sides a code can be aligned to. Any other value gives `center`.
const SIDES: [&str; 2] = ["left", "right"];

/// `<code-box>482 913</code-box>`
///
/// A box for a code that the reader types or copies: a one-time code, a
/// license key, a coupon. The look comes from the stylesheet (`$code-box-*`
/// variables): a monospace font, wide letters, and no hyphen where a long
/// code breaks. `color` is a color of the theme, as on `<callout>`.
/// `size="sm"` is the look for a long value that the reader copies.
///
/// The space around the code in the source is left out: a reader who
/// selects the box to copy the code would take it along.
///
/// The alignment is written on the cell, in the attribute and in the
/// style: the rules for table cells of the stylesheet align text to the
/// left, and a style in the markup wins over them.
pub fn make_code_box(el: &El) -> String {
    let attrs = el.attrs();
    let inner = el.inner().trim();
    let classes = build_classes("code-box", el);

    let mut cell = vec!["code-box-inner".to_string()];
    cell.extend(el.attr("color").filter(|color| !color.is_empty()));
    // The class has the older name of the size, which still works.
    let is_small = el
        .attr("size")
        .is_some_and(|size| size == "sm" || size == "small");
    cell.extend(is_small.then(|| "small".to_string()));
    let cell = cell.join(" ");

    let align = el
        .attr("align")
        .filter(|align| SIDES.contains(&align.as_str()))
        .unwrap_or_else(|| "center".to_string());

    let space = space_row("code-box-space", pixels(el, "spacing", SPACING));

    format!(
        r#"<table role="presentation"{attrs} class="{classes}" width="100%" cellpadding="0" cellspacing="0"><tbody><tr><td class="{cell}" align="{align}" style="text-align: {align};">{inner}</td></tr>{space}</tbody></table>"#
    )
}
