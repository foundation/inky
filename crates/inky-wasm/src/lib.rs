use inky_core::validate;
use inky_core::{Config, Inky, OutputMode};
use wasm_bindgen::prelude::*;

/// Transform Inky HTML into email-safe table markup.
#[wasm_bindgen]
pub fn transform(html: &str) -> String {
    Inky::new().transform(html)
}

/// Transform with a custom column count.
#[wasm_bindgen]
pub fn transform_with_config(html: &str, column_count: u32) -> String {
    let config = Config {
        column_count,
        ..Default::default()
    };
    Inky::with_config(config).transform(html)
}

/// Transform using hybrid output mode (div + MSO ghost tables).
#[wasm_bindgen]
pub fn transform_hybrid(html: &str) -> String {
    let config = Config {
        output_mode: OutputMode::Hybrid,
        ..Default::default()
    };
    Inky::with_config(config).transform(html)
}

/// Transform Inky HTML and inline CSS from `<style>` blocks.
/// Falls back to plain transform if inlining fails.
#[wasm_bindgen]
pub fn transform_inline(html: &str) -> String {
    match Inky::new().transform_and_inline(html, None) {
        Ok(r) => r,
        Err(_) => Inky::new().transform(html),
    }
}

/// Transform Inky HTML with MiniJinja data merge, then inline CSS.
///
/// `data_json` is a JSON string with merge variables.
/// Missing keys render as empty strings (lenient mode).
/// Falls back to plain transform if CSS inlining fails.
#[wasm_bindgen]
pub fn transform_with_data(html: &str, data_json: &str) -> String {
    let data: serde_json::Value = match serde_json::from_str(data_json) {
        Ok(v) => v,
        Err(e) => return format!("<!-- Data parse error: {} -->", e),
    };
    let merged = match inky_core::templating::render_template(html, &data, false) {
        Ok(r) => r,
        Err(e) => return format!("<!-- Template error: {} -->", e),
    };
    match Inky::new().transform_and_inline(&merged, None) {
        Ok(r) => r,
        Err(_) => Inky::new().transform(&merged),
    }
}

/// Migrate v1 Inky syntax to v2.
/// Returns the migrated HTML string.
#[wasm_bindgen]
pub fn migrate(html: &str) -> String {
    inky_core::migrate::migrate(html).html
}

/// Migrate v1 syntax and return a JSON object with `html`, `changes` and
/// `notes` fields. A note is something migrate left for the author to look
/// at, such as a plain `<blockquote>` that is a component in v2.
#[wasm_bindgen]
pub fn migrate_with_details(html: &str) -> String {
    let result = inky_core::migrate::migrate(html);
    let changes: Vec<&str> = result
        .changes
        .iter()
        .map(|c| c.description.as_str())
        .collect();
    serde_json::json!({
        "html": result.html,
        "changes": changes,
        "notes": result.notes,
    })
    .to_string()
}

/// Validate an Inky template and return diagnostics as JSON.
///
/// Returns a JSON array of objects with `severity`, `rule` and `message`,
/// and where they are known `line`, `column`, `element` (the tag as written)
/// and `fix`.
#[wasm_bindgen]
pub fn validate(html: &str) -> String {
    let config = Config::default();
    diagnostics_to_json(&validate::validate(html, &config))
}

/// Validate with a custom column count.
#[wasm_bindgen]
pub fn validate_with_config(html: &str, column_count: u32) -> String {
    let config = Config {
        column_count,
        ..Default::default()
    };
    diagnostics_to_json(&validate::validate(html, &config))
}

/// Validate with options, given as a JSON object: `disable` (list of rule
/// ids to turn off), `fragment` (true when the template is a part of an
/// email, which skips the rules for a whole email) and `columns` (12).
///
/// Returns `{"ok": true, "diagnostics": [...]}`, or
/// `{"ok": false, "error": "..."}` when the options are not valid.
#[wasm_bindgen]
pub fn validate_with_options(html: &str, options_json: &str) -> String {
    let fail = |message: String| serde_json::json!({ "ok": false, "error": message }).to_string();
    let options: serde_json::Value = if options_json.trim().is_empty() {
        serde_json::json!({})
    } else {
        match serde_json::from_str(options_json) {
            Ok(options) => options,
            Err(e) => return fail(format!("Invalid options JSON: {}", e)),
        }
    };
    // An option of the wrong type is an error, not a default: a rule that
    // was meant to be off must not stay on without a word.
    let mut disabled: Vec<String> = Vec::new();
    match &options["disable"] {
        serde_json::Value::Null => {}
        serde_json::Value::Array(list) => {
            for id in list {
                match id.as_str() {
                    Some(id) => disabled.push(id.to_string()),
                    None => return fail("disable takes a list of rule ids".to_string()),
                }
            }
        }
        _ => return fail("disable takes a list of rule ids".to_string()),
    }
    let columns = match &options["columns"] {
        serde_json::Value::Null => 12,
        value => match value.as_u64().and_then(|n| u32::try_from(n).ok()) {
            Some(n) if n > 0 => n,
            _ => return fail("columns takes a whole number, 1 or more".to_string()),
        },
    };
    let fragment = match &options["fragment"] {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(on) => *on,
        _ => return fail("fragment takes true or false".to_string()),
    };
    if let Some(unknown) = disabled.iter().find(|id| validate::rule(id).is_none()) {
        return fail(format!("Unknown validation rule '{}'", unknown));
    }
    let config = Config {
        column_count: columns,
        ..Default::default()
    };
    let options = validate::ValidateOptions { disabled, fragment };
    let diagnostics = validate::validate_with(html, &config, &options);
    serde_json::json!({ "ok": true, "diagnostics": diagnostics }).to_string()
}

/// The Inky components as a JSON array: for each one its `tag`, `summary`,
/// `since` ("v1" or "v2"), `aliases`, `html_element` (the tag is also a
/// standard HTML element), `attributes` and an `example`.
#[wasm_bindgen]
pub fn components() -> String {
    serde_json::to_string(&inky_core::catalog::components(&Config::default()))
        .unwrap_or_else(|_| "[]".to_string())
}

/// The components a template uses, as a JSON array of `tag`, `count` and
/// `html_element`, in the order they first appear.
#[wasm_bindgen]
pub fn components_used(html: &str) -> String {
    serde_json::to_string(&inky_core::catalog::usage(html, &Config::default()))
        .unwrap_or_else(|_| "[]".to_string())
}

/// The validation rules as a JSON array: for each one its `id`, `severity`,
/// `stage`, `summary`, `fix` and `whole_email` (skipped for a fragment).
#[wasm_bindgen]
pub fn rules() -> String {
    serde_json::to_string(validate::rules()).unwrap_or_else(|_| "[]".to_string())
}

fn diagnostics_to_json(diagnostics: &[validate::Diagnostic]) -> String {
    serde_json::to_string(diagnostics).unwrap_or_else(|_| "[]".to_string())
}

/// Convert HTML to plain text for multipart email.
#[wasm_bindgen]
pub fn to_plain_text(html: &str) -> String {
    inky_core::plaintext::html_to_plain_text(html)
}

/// Get the Inky version.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
