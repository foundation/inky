//! Encoding of text for HTML. Each function encodes the characters that are
//! not safe in the place where its result is written.

/// Replace each character that `entity` has an answer for.
fn encode(value: &str, entity: fn(char) -> Option<&'static str>) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match entity(ch) {
            Some(encoded) => out.push_str(encoded),
            None => out.push(ch),
        }
    }
    out
}

/// A text node, the same way html5ever's serializer writes it.
pub(crate) fn text(value: &str) -> String {
    encode(value, |ch| match ch {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '\u{a0}' => Some("&nbsp;"),
        _ => None,
    })
}

/// An attribute value in double quotes, the same way html5ever's serializer
/// writes it.
pub(crate) fn attribute(value: &str) -> String {
    encode(value, |ch| match ch {
        '&' => Some("&amp;"),
        '"' => Some("&quot;"),
        '\u{a0}' => Some("&nbsp;"),
        _ => None,
    })
}

/// A value that a component writes into markup: safe as text and in an
/// attribute in double quotes.
pub(crate) fn markup(value: &str) -> String {
    encode(value, |ch| match ch {
        '&' => Some("&amp;"),
        '"' => Some("&quot;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '\u{a0}' => Some("&nbsp;"),
        _ => None,
    })
}

/// A value merged into a template: safe as text and in an attribute in
/// double or single quotes. The template engine's own escape also encodes
/// `/`, which would write every link of an email as `https:&#x2f;&#x2f;...`:
/// valid, but a form that spam filters distrust.
#[cfg(feature = "templating")]
pub(crate) fn merged(value: &str) -> String {
    encode(value, |ch| match ch {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        '\'' => Some("&#x27;"),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: &str = "a & b <c> \"d\" 'e' f\u{a0}g /h";

    #[test]
    fn text_keeps_quotes() {
        assert_eq!(text(ALL), "a &amp; b &lt;c&gt; \"d\" 'e' f&nbsp;g /h");
    }

    #[test]
    fn an_attribute_keeps_angle_brackets() {
        assert_eq!(
            attribute(ALL),
            "a &amp; b <c> &quot;d&quot; 'e' f&nbsp;g /h"
        );
    }

    #[test]
    fn markup_is_safe_as_text_and_in_double_quotes() {
        assert_eq!(
            markup(ALL),
            "a &amp; b &lt;c&gt; &quot;d&quot; 'e' f&nbsp;g /h"
        );
    }

    #[cfg(feature = "templating")]
    #[test]
    fn a_merged_value_keeps_slashes_and_encodes_both_quotes() {
        assert_eq!(
            merged(ALL),
            "a &amp; b &lt;c&gt; &quot;d&quot; &#x27;e&#x27; f\u{a0}g /h"
        );
    }
}
