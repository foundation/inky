use scraper::ElementRef;

/// Attributes that should not be passed through to the output HTML.
const IGNORED_ATTRIBUTES: &[&str] = &[
    "class",
    "id",
    "href",
    "size",
    "size-sm",
    "size-lg",
    "large",
    "no-expander",
    "small",
    "target",
    // v2 attribute names
    "sm",
    "lg",
    "height",
    "up",
    "retina",
    "color",
    "direction",
    // new component attributes
    "align",
    "background",
    "platform",
    "icon",
    "poster",
    "src",
    "alt",
    "width",
    "image",
    "title",
    "cite",
    "author",
    "text-color",
    "type",
    // bulletproof button attributes
    "bulletproof",
    "bg-color",
    "radius",
    // bare button style attributes (each becomes a class)
    "expand",
    "expanded",
    "rounded",
    "hollow",
];

/// Extract passthrough attributes from an element, excluding ignored ones.
/// Returns a string like ` foo="bar" baz="qux"`.
pub fn get_attrs(element: &ElementRef) -> String {
    let mut result = String::new();
    for (key, value) in element.value().attrs() {
        if !IGNORED_ATTRIBUTES.contains(&key) {
            result.push(' ');
            result.push_str(key);
            result.push_str("=\"");
            result.push_str(&escape_html(value));
            result.push('"');
        }
    }
    result
}

/// Get the value of a specific attribute from an element, encoded for HTML.
///
/// The parser decodes attribute values, and components write them back into
/// markup, so the value is encoded again here. It is safe in a quoted
/// attribute and as text.
pub fn get_attr(element: &ElementRef, name: &str) -> Option<String> {
    element.value().attr(name).map(escape_html)
}

/// Encode a decoded value so that it adds no markup where it is written.
pub fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\u{a0}' => out.push_str("&nbsp;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Keep one CSS value: everything before the first `;`, without braces.
///
/// A value written into a `style` attribute must not add a declaration.
pub fn css_value(value: &str) -> String {
    value
        .split(';')
        .next()
        .unwrap_or_default()
        .replace(['{', '}'], "")
        .trim()
        .to_string()
}

/// Encode a URL for use inside `url('...')` in a `style` attribute.
pub fn css_url(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\'' => out.push_str("%27"),
            '(' => out.push_str("%28"),
            ')' => out.push_str("%29"),
            '\\' => out.push_str("%5C"),
            '\n' | '\r' => {}
            _ => out.push(ch),
        }
    }
    out
}

/// Write a `target` attribute. A plain token keeps the unquoted v1 form
/// (`target=_blank`); any other value is quoted.
pub fn target_attr(value: &str) -> String {
    let is_token = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if is_token {
        format!(" target={}", value)
    } else {
        format!(" target=\"{}\"", value)
    }
}

/// Get class list from an element.
pub fn get_classes(element: &ElementRef) -> Vec<String> {
    match element.value().attr("class") {
        Some(class_str) => class_str.split_whitespace().map(escape_html).collect(),
        None => vec![],
    }
}

/// Check if an element has a specific class.
pub fn has_class(element: &ElementRef, class: &str) -> bool {
    get_classes(element).iter().any(|c| c == class)
}

/// Extract a CSS property value from an inline style string.
/// e.g. `extract_css_property("color: red; font-size: 14px", "color")` => `Some("red")`
pub fn extract_css_property(style: &str, property: &str) -> Option<String> {
    for decl in style.split(';') {
        let decl = decl.trim();
        if let Some(colon_pos) = decl.find(':') {
            let prop = decl[..colon_pos].trim();
            if prop.eq_ignore_ascii_case(property) {
                let value = decl[colon_pos + 1..].trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}
