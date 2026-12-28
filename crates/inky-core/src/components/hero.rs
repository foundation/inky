use super::El;

/// `<hero background="hero.jpg" width="600" height="400">Content</hero>`
///
/// Full-width background image section with overlaid content.
/// Uses VML for Outlook support, CSS background-image for modern clients.
pub fn make_hero(el: &El) -> String {
    let background = el.attr("background").unwrap_or_default();
    let css_background = crate::attrs::css_url(&background);
    let width = el.css_attr("width").unwrap_or_else(|| "600".to_string());
    let height = el.css_attr("height").unwrap_or_else(|| "400".to_string());
    let inner = el.inner();

    let mut classes = vec!["hero".to_string()];
    classes.extend(el.classes());
    let class_str = classes.join(" ");

    let mut html = String::new();

    // Outlook VML background
    html.push_str(&format!(
        "<!--[if mso]>\n<v:rect xmlns:v=\"urn:schemas-microsoft-com:vml\" fill=\"true\" stroke=\"false\" style=\"width:{}px;height:{}px;\">\n<v:fill type=\"frame\" src=\"{}\" />\n<v:textbox style=\"mso-fit-shape-to-text:true\" inset=\"0,0,0,0\">\n<![endif]-->\n",
        width, height, background
    ));

    // Modern clients: CSS background-image
    html.push_str(&format!(
        r#"<table role="presentation" class="{}" width="{}" cellpadding="0" cellspacing="0" style="background-image: url('{}'); background-size: cover; background-position: center center; background-repeat: no-repeat; width: {}px;"><tbody><tr><td style="padding: 0;">{}</td></tr></tbody></table>"#,
        class_str, width, css_background, width, inner
    ));

    // Close Outlook VML
    html.push_str("\n<!--[if mso]>\n</v:textbox>\n</v:rect>\n<![endif]-->");

    html
}
