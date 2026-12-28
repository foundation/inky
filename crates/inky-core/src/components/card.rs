use super::El;

/// `<card image="photo.jpg" title="Card Title" href="...">Card body text</card>`
///
/// A card with an optional image, title and body. The look comes from the
/// stylesheet (`$card-*` variables).
pub fn make_card(el: &El) -> String {
    let attrs = el.attrs();
    let image = el.attr("image");
    let title = el.attr("title");
    let href = el.attr("href");
    let inner = el.inner();

    let mut classes = vec!["card".to_string()];
    classes.extend(el.classes());
    let class_str = classes.join(" ");

    let mut content = String::new();

    // Optional image row
    if let Some(img_url) = image {
        let img_html = format!(
            r#"<img src="{}" alt="" width="100%" style="display: block; border: 0;">"#,
            img_url
        );
        let wrapped = if let Some(ref url) = href {
            format!(r#"<a href="{}" target="_blank">{}</a>"#, url, img_html)
        } else {
            img_html
        };
        content.push_str(&format!(
            r#"<tr><td class="card-image">{}</td></tr>"#,
            wrapped
        ));
    }

    // Optional title row
    if let Some(title_text) = title {
        content.push_str(&format!(
            r#"<tr><td class="card-title">{}</td></tr>"#,
            title_text
        ));
    }

    // Body content row
    if !inner.trim().is_empty() {
        content.push_str(&format!(r#"<tr><td class="card-body">{}</td></tr>"#, inner));
    }

    format!(
        r#"<table role="presentation"{} class="{}" width="100%" cellpadding="0" cellspacing="0"><tbody>{}</tbody></table>"#,
        attrs, class_str, content
    )
}
