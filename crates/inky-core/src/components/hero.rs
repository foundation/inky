use super::helpers::Background;
use super::El;

/// `<hero background="hero.jpg" width="600" height="400">Content</hero>`
///
/// Full-width background image section with overlaid content.
/// Uses VML for Outlook support, CSS background-image for modern clients.
pub fn make_hero(el: &El) -> String {
    let mut background = Background::of(el);
    // A hero is its image: without an address it still writes the markup
    // of one, and the validator reports it.
    background.image.get_or_insert_with(String::new);
    let width = el.css_attr("width").unwrap_or_else(|| "600".to_string());
    let height = el.css_attr("height").unwrap_or_else(|| "400".to_string());
    let inner = el.inner();

    let mut classes = vec!["hero".to_string()];
    classes.extend(el.classes());
    let class_str = classes.join(" ");

    let mut html = String::new();

    // Outlook VML background
    html.push_str(&format!(
        "<!--[if mso]>\n{}<![endif]-->\n",
        background.vml_open(&format!("width:{width}px;height:{height}px;"))
    ));

    // Modern clients: CSS background-image
    html.push_str(&format!(
        r#"<table role="presentation" class="{}" width="{}" cellpadding="0" cellspacing="0"{} style="{} width: {}px;"><tbody><tr><td style="padding: 0;">{}</td></tr></tbody></table>"#,
        class_str,
        width,
        background.bgcolor_attr(),
        background.css(),
        width,
        inner
    ));

    // Close Outlook VML
    html.push_str(&format!(
        "\n<!--[if mso]>\n{}<![endif]-->",
        Background::VML_CLOSE
    ));

    html
}
