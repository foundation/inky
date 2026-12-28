use minijinja::value::{Serde, Value};
use minijinja::{AutoEscape, Environment, Error, Output, State, UndefinedBehavior};
use serde_json::Value as JsonValue;

use crate::InkyError;

/// Render a MiniJinja template string with the provided JSON data.
///
/// A value is escaped for HTML where it is inserted, in text and in
/// attributes, so a value from a person cannot add markup. A template marks
/// a value that is HTML with the `safe` filter: `{{ body | safe }}`.
///
/// When `strict` is false (the default), missing variables render as empty strings.
/// When `strict` is true, missing variables cause an error.
pub fn render_template(
    template: &str,
    data: &JsonValue,
    strict: bool,
) -> Result<String, InkyError> {
    let mut env = Environment::new();
    // The template is an email: escape every value for HTML. Without this,
    // the engine decides by file extension, and the template has no name.
    env.set_auto_escape_callback(|_| AutoEscape::Html);
    env.set_formatter(format_value);
    env.add_filter("e", escape_filter);
    env.add_filter("escape", escape_filter);
    if strict {
        env.set_undefined_behavior(UndefinedBehavior::Strict);
    } else {
        env.set_undefined_behavior(UndefinedBehavior::Lenient);
    }

    env.add_template("__inky__", template)
        .map_err(|e| InkyError::Template(format!("Template parse error: {}", e)))?;

    let tmpl = env
        .get_template("__inky__")
        .map_err(|e| InkyError::Template(format!("Template error: {}", e)))?;

    let ctx = Value::from(Serde(data));
    tmpl.render(ctx)
        .map_err(|e| InkyError::Template(format!("Template render error: {}", e)))
}

/// Escape a string for HTML text and for a quoted attribute. The engine's
/// own escape also encodes `/`, which would write every link of an email as
/// `https:&#x2f;&#x2f;...`: valid, but a form that spam filters distrust.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Write a value into the email: a string is escaped unless the template
/// marked it as HTML. Other values are written by the engine.
fn format_value(out: &mut Output, state: &mut State, value: &Value) -> Result<(), Error> {
    match value.as_str() {
        Some(text) if !value.is_safe() && matches!(state.auto_escape(), AutoEscape::Html) => {
            out.write_str(&escape_html(text)).map_err(Error::from)
        }
        _ => minijinja::escape_formatter(out, state, value),
    }
}

/// The `e` and `escape` filters, with the same escaping as a plain value.
/// The result is marked as HTML, so it is not escaped a second time.
fn escape_filter(value: Value) -> Value {
    if value.is_safe() {
        return value;
    }
    let text = match value.as_str() {
        Some(text) => text.to_string(),
        None if value.is_undefined() || value.is_none() => String::new(),
        None => value.to_string(),
    };
    Value::from_safe_string(escape_html(&text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_variable_substitution() {
        let result = render_template("Hello {{ name }}!", &json!({"name": "World"}), false);
        assert_eq!(result.unwrap(), "Hello World!");
    }

    #[test]
    fn test_conditional_true() {
        let tmpl = "{% if show %}visible{% endif %}";
        let result = render_template(tmpl, &json!({"show": true}), false);
        assert_eq!(result.unwrap(), "visible");
    }

    #[test]
    fn test_conditional_false() {
        let tmpl = "{% if show %}visible{% endif %}";
        let result = render_template(tmpl, &json!({"show": false}), false);
        assert_eq!(result.unwrap(), "");
    }

    #[test]
    fn test_loop() {
        let tmpl = "{% for item in items %}{{ item }} {% endfor %}";
        let result = render_template(tmpl, &json!({"items": ["a", "b", "c"]}), false);
        assert_eq!(result.unwrap(), "a b c ");
    }

    #[test]
    fn test_missing_key_lenient() {
        let result = render_template("Hello {{ name }}!", &json!({}), false);
        assert_eq!(result.unwrap(), "Hello !");
    }

    #[test]
    fn test_missing_key_strict() {
        let result = render_template("Hello {{ name }}!", &json!({}), true);
        assert!(result.is_err());
    }

    #[test]
    fn test_nested_data() {
        let tmpl = "{{ user.name }} ({{ user.email }})";
        let data = json!({"user": {"name": "Alice", "email": "alice@example.com"}});
        let result = render_template(tmpl, &data, false);
        assert_eq!(result.unwrap(), "Alice (alice@example.com)");
    }

    #[test]
    fn test_filter() {
        let result = render_template("{{ name | upper }}", &json!({"name": "hello"}), false);
        assert_eq!(result.unwrap(), "HELLO");
    }

    #[test]
    fn template_error_variant_and_prefix() {
        let data = serde_json::json!({});
        let err = render_template("{% invalid", &data, false).unwrap_err();
        assert!(matches!(err, crate::InkyError::Template(_)));
        assert!(
            err.to_string().starts_with("Template parse error:"),
            "prefix changed: {err}"
        );
    }

    #[test]
    fn test_html_in_template() {
        let tmpl = r#"<button href="{{ url }}">{{ text }}</button>"#;
        let data = json!({"url": "https://example.com", "text": "Click me"});
        let result = render_template(tmpl, &data, false);
        assert_eq!(
            result.unwrap(),
            r#"<button href="https://example.com">Click me</button>"#
        );
    }
}
