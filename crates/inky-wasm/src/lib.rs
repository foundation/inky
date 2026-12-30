//! The WebAssembly module. Each function calls `inky_core`. What a function
//! does is in `inky_core`: the C library calls the same code, so every
//! language gets the same answer.

use inky_core::include::IncludeResolver;
use inky_core::{api, Config, Inky, InkyError, OutputMode};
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
    api::transform_inline(html)
}

/// Transform Inky HTML with MiniJinja data merge, then inline CSS.
///
/// `data_json` is a JSON string with merge variables.
/// Missing keys render as empty strings (lenient mode).
/// Falls back to plain transform if CSS inlining fails.
///
/// Throws an `Error` when `data_json` is not valid JSON, or when the
/// template cannot be parsed or rendered.
#[wasm_bindgen]
pub fn transform_with_data(html: &str, data_json: &str) -> Result<String, JsError> {
    api::transform_with_data(html, data_json).map_err(|e| JsError::new(&e.to_string()))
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
    api::migrate_with_details(html)
}

/// Validate an Inky template and return diagnostics as JSON.
///
/// Returns a JSON array of objects with `severity`, `rule` and `message`,
/// and where they are known `line`, `column`, `element` (the tag as written)
/// and `fix`.
#[wasm_bindgen]
pub fn validate(html: &str) -> String {
    api::validate(html, None)
}

/// Validate with a custom column count.
#[wasm_bindgen]
pub fn validate_with_config(html: &str, column_count: u32) -> String {
    api::validate(html, Some(column_count))
}

/// Validate with options, given as a JSON object: `disable` (list of rule
/// ids to turn off), `fragment` (true when the template is a part of an
/// email, which skips the rules for a whole email) and `columns` (12).
///
/// Returns `{"ok": true, "diagnostics": [...]}`, or
/// `{"ok": false, "error": "..."}` when the options are not valid.
#[wasm_bindgen]
pub fn validate_with_options(html: &str, options_json: &str) -> String {
    api::validate_with_options(html, Some(options_json))
}

/// The Inky components as a JSON array: for each one its `tag`, `summary`,
/// `since` ("v1" or "v2"), `aliases`, `html_element` (the tag is also a
/// standard HTML element), `attributes` and an `example`.
#[wasm_bindgen]
pub fn components() -> String {
    api::components()
}

/// The components a template uses, as a JSON array of `tag`, `count` and
/// `html_element`, in the order they first appear.
#[wasm_bindgen]
pub fn components_used(html: &str) -> String {
    api::components_used(html)
}

/// The validation rules as a JSON array: for each one its `id`, `severity`,
/// `stage`, `summary`, `fix` and `whole_email` (skipped for a fragment).
#[wasm_bindgen]
pub fn rules() -> String {
    api::rules()
}

/// The variables of the stylesheet that the `variables` option of `build`
/// can set, as a JSON array: for each one its `name`, `default`, `group`
/// and, for some, a `description`.
#[wasm_bindgen]
pub fn variables() -> String {
    api::variables()
}

/// The files of a build, read by a JavaScript function `(path) => string`.
/// The function gives the content of the file, or `undefined` or `null`
/// when there is no such file. It may throw.
struct JsFiles<'a>(&'a js_sys::Function);

impl IncludeResolver for JsFiles<'_> {
    fn resolve(&self, path: &str) -> Result<String, InkyError> {
        let failed =
            |reason: String| InkyError::Include(format!("Failed to include '{path}': {reason}"));

        match self.0.call1(&JsValue::NULL, &JsValue::from_str(path)) {
            Ok(content) => content
                .as_string()
                .ok_or_else(|| failed("there is no file with that name".to_string())),
            Err(thrown) => Err(failed(thrown_message(&thrown))),
        }
    }
}

/// What a JavaScript function threw, as text.
fn thrown_message(thrown: &JsValue) -> String {
    if let Some(error) = thrown.dyn_ref::<js_sys::Error>() {
        return String::from(error.message());
    }
    thrown
        .as_string()
        .unwrap_or_else(|| "the file could not be read".to_string())
}

/// Run the build pipeline on one template: layout, includes and custom
/// components, data merge, the Inky stylesheet, the component transform,
/// CSS inlining and cleanup. This is the pipeline of `inky build`.
///
/// `options_json` is a JSON object with the build options, and `data` for
/// the merge variables. `read_file` is a function `(path) => string` that
/// gives the content of a file the template names: the layout, an include,
/// a custom component (`components/card.inky`), a linked SCSS or CSS file.
/// Without it, a build reads no files.
///
/// Returns
/// `{"ok": true, "html": "...", "warnings": [...], "components": [...]}`,
/// with `"text"` when `plain_text` is on, or
/// `{"ok": false, "error": "...", "warnings": [...]}`.
#[wasm_bindgen]
pub fn build(html: &str, options_json: &str, read_file: Option<js_sys::Function>) -> String {
    match &read_file {
        Some(read_file) => {
            api::build_with_files(html, Some(&JsFiles(read_file)), Some(options_json))
        }
        None => api::build_with_files(html, None, Some(options_json)),
    }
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
