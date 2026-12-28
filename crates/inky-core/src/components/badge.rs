use super::El;

/// `<badge color="#e74c3c">New</badge>`
///
/// A small pill label for a status or a tag. The look comes from the
/// stylesheet (`$badge-*` variables); the `color` (background) and
/// `text-color` attributes are written inline.
pub fn make_badge(el: &El) -> String {
    let attrs = el.attrs();
    let inner = el.inner();

    let mut classes = vec!["badge".to_string()];
    classes.extend(el.classes());
    let class_str = classes.join(" ");

    let mut styles = Vec::new();
    if let Some(color) = el.css_attr("color") {
        styles.push(format!("background-color: {color};"));
    }
    if let Some(color) = el.css_attr("text-color") {
        styles.push(format!("color: {color};"));
    }
    let style = if styles.is_empty() {
        String::new()
    } else {
        format!(r#" style="{}""#, styles.join(" "))
    };

    format!(r#"<span{attrs} class="{class_str}"{style}>{inner}</span>"#)
}
