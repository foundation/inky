use super::El;

/// The end of the class the stylesheet has for a type. The classes have the
/// names the types had before, `info` and `error`, which still work.
fn type_class(alert_type: &str) -> &str {
    match alert_type {
        "primary" => "info",
        "alert" => "error",
        other => other,
    }
}

/// `<alert type="success">Operation completed!</alert>`
///
/// A notice banner. `type` is a color of the theme: `primary` (default),
/// `success`, `warning` or `alert`. Each has its colors in the stylesheet
/// (`$alert-box-*` variables). A `color` attribute sets the background
/// inline.
pub fn make_alert(el: &El) -> String {
    let attrs = el.attrs();
    let alert_type = el.attr("type").unwrap_or_else(|| "primary".to_string());
    let inner = el.inner();

    let mut classes = vec![
        "alert".to_string(),
        format!("alert-{}", type_class(&alert_type)),
    ];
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
