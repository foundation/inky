use super::El;

/// `<alert type="success">Operation completed!</alert>`
///
/// A notice banner. `type` is `info` (default), `success`, `warning` or
/// `error`; each has its colors in the stylesheet (`$alert-box-*`
/// variables). A `color` attribute sets the background inline.
pub fn make_alert(el: &El) -> String {
    let attrs = el.attrs();
    let alert_type = el.attr("type").unwrap_or_else(|| "info".to_string());
    let inner = el.inner();

    let mut classes = vec!["alert".to_string(), format!("alert-{}", alert_type)];
    classes.extend(el.classes());
    let class_str = classes.join(" ");

    let style = match el.css_attr("color") {
        Some(color) => format!(r#" style="background-color: {color};""#),
        None => String::new(),
    };

    format!(
        r#"<table role="presentation"{attrs} class="{class_str}" width="100%" cellpadding="0" cellspacing="0"><tbody><tr><td class="alert-inner"{style}>{inner}</td></tr></tbody></table>"#
    )
}
