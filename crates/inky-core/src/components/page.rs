use super::helpers::build_classes;
use super::El;

/// <page>: the table that every email starts with. It is as wide as the
/// window, carries the background of the page, and centers its content.
///
/// The engine renders the content as the content of a `<center>`, so
/// `el.inner()` is already centered.
pub fn make_page(el: &El) -> String {
    let attrs = el.attrs();
    let classes = build_classes("body", el);
    let inner = el.inner();
    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0"{attrs} class="{classes}"><tbody><tr><td class="center" align="center" valign="top"><center>{inner}</center></td></tr></tbody></table>"#
    )
}
