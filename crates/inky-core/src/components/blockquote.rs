use super::El;

/// `<blockquote author="Ada Lovelace" cite="https://example.com/source">Quoted text</blockquote>`
///
/// A quote with a rule on its left and an optional author line. The look
/// comes from the stylesheet (`$blockquote-*` variables); only the `color`
/// (rule) and `background` attributes are written inline.
///
/// `author` is the name under the quote. `cite` is the source address, as in
/// HTML: it turns the author into a link. A `cite` that is not an address is
/// used as the author when there is no `author`, as it was before `author`
/// existed.
///
/// Note: this takes over the standard HTML `<blockquote>` element. Wrap one
/// in `<raw>` to keep it as written.
pub fn make_blockquote(el: &El) -> String {
    let attrs = el.attrs();
    let inner = el.inner();

    let cite = el.attr("cite").filter(|value| !value.is_empty());
    let link = cite.clone().filter(|value| is_address(value));
    let author = el.attr("author").filter(|value| !value.is_empty()).or(cite);

    let mut styles = Vec::new();
    if let Some(color) = el.css_attr("color") {
        // The table has one border, the rule. It is on the side the
        // text starts on, which the stylesheet knows, so the color is
        // given for every side.
        styles.push(format!("border-color: {color};"));
    }
    let background = el.css_attr("background");
    if let Some(background) = &background {
        styles.push(format!("background-color: {background};"));
    }
    let style = if styles.is_empty() {
        String::new()
    } else {
        format!(r#" style="{}""#, styles.join(" "))
    };

    let mut classes = vec!["blockquote".to_string()];
    if background.is_some() {
        classes.push("has-background".to_string());
    }
    classes.extend(el.classes());
    let class_str = classes.join(" ");

    let mut content = format!(r#"<tr><td class="blockquote-inner">{inner}</td></tr>"#);
    if let Some(author) = author {
        let author = match link {
            Some(href) => format!(r#"<a href="{href}">{author}</a>"#),
            None => author,
        };
        content.push_str(&format!(
            r#"<tr><td class="blockquote-cite">&mdash; {author}</td></tr>"#
        ));
    }

    format!(
        r#"<table role="presentation"{attrs} class="{class_str}" width="100%" cellpadding="0" cellspacing="0"{style}><tbody>{content}</tbody></table>"#
    )
}

/// True when a `cite` value is a web address and not a name.
fn is_address(value: &str) -> bool {
    let value = value.trim_start().to_ascii_lowercase();
    value.starts_with("http://") || value.starts_with("https://")
}
