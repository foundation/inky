//! Inky as text in, text out: the functions that the C library and the
//! WebAssembly module pass through to their callers. They live here, once,
//! so that PHP, Python, Ruby, Go and Node all get the same answer.
//!
//! Lists and results are JSON text. A function that takes options takes
//! them as the text of a JSON object.

use serde_json::json;

use crate::json::Fields;
use crate::validate::ValidateOptions;
use crate::{catalog, migrate, validate, Config};

fn list<T: serde::Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "[]".to_string())
}

/// What validation finds in a template, as a JSON array. Each entry has
/// `severity`, `rule` and `message`, and where they are known `line`,
/// `column`, `element` (the tag as written) and `fix`.
pub fn validate(html: &str, columns: Option<u32>) -> String {
    let config = Config {
        column_count: columns.unwrap_or(Config::default().column_count),
        ..Config::default()
    };
    list(&validate::validate(html, &config))
}

/// Validate with options: `disable` (a list of rule ids to turn off),
/// `fragment` (true when the template is a part of an email, which skips
/// the rules for a whole email) and `columns` (12).
///
/// The answer is `{"ok": true, "diagnostics": [...]}` with the entries of
/// [`validate`], or `{"ok": false, "error": "..."}` when an option is not
/// valid: not JSON, of the wrong kind, or a rule id that does not exist.
pub fn validate_with_options(html: &str, options_json: Option<&str>) -> String {
    match validate_request(options_json) {
        Ok((config, options)) => {
            let diagnostics = validate::validate_with(html, &config, &options);
            json!({ "ok": true, "diagnostics": diagnostics }).to_string()
        }
        Err(message) => json!({ "ok": false, "error": message }).to_string(),
    }
}

fn validate_request(options_json: Option<&str>) -> Result<(Config, ValidateOptions), String> {
    let value = crate::json::parse(options_json)?;
    let fields = Fields::of(&value)?;
    let options = ValidateOptions {
        disabled: fields.list("disable", "rule ids")?.unwrap_or_default(),
        fragment: fields.flag("fragment")?.unwrap_or(false),
    };
    let mut config = Config::default();
    if let Some(columns) = fields.count("columns")? {
        config.column_count = columns;
    }
    options.check()?;
    Ok((config, options))
}

/// Migrate v1 syntax. The answer is a JSON object with `html`, `changes`
/// and `notes`. A note is something migrate left for the author to look at,
/// such as a plain `<blockquote>` that is a component in v2.
pub fn migrate_with_details(html: &str) -> String {
    let result = migrate::migrate(html);
    let changes: Vec<&str> = result
        .changes
        .iter()
        .map(|change| change.description.as_str())
        .collect();
    json!({ "html": result.html, "changes": changes, "notes": result.notes }).to_string()
}

/// The Inky components as a JSON array: for each one its `tag`, `summary`,
/// `since` ("v1" or "v2"), `aliases`, `html_element` (the tag is also a
/// standard HTML element), `attributes` and an `example`.
pub fn components() -> String {
    list(&catalog::components(&Config::default()))
}

/// The components a template uses, as a JSON array of `tag`, `count` and
/// `html_element`, in the order they first appear.
pub fn components_used(html: &str) -> String {
    list(&catalog::usage(html, &Config::default()))
}

/// The validation rules as a JSON array: for each one its `id`, `severity`,
/// `stage`, `summary`, `fix` and `whole_email` (skipped for a fragment).
pub fn rules() -> String {
    list(validate::rules())
}

/// The variables of the stylesheet that a build can set, as a JSON list:
/// `name`, `default`, `group` and, for some, `description`.
#[cfg(feature = "pipeline")]
pub fn variables() -> String {
    list(crate::scss::variables())
}

/// Transform a template and move the CSS of its `<style>` blocks into
/// `style` attributes. CSS that cannot be inlined is left in its block: the
/// answer is then the transformed template.
#[cfg(feature = "css-inlining")]
pub fn transform_inline(html: &str) -> String {
    let inky = crate::Inky::new();
    inky.transform_and_inline(html, None)
        .unwrap_or_else(|_| inky.transform(html))
}

/// Merge data into a template, then [`transform_inline`] it. `data_json` is
/// a JSON object of merge variables; a variable that is not there renders
/// as nothing.
///
/// Data that is not JSON and a template that MiniJinja cannot parse or
/// render are errors: an email with its blanks not filled in must not go
/// out as if it were finished.
#[cfg(all(feature = "css-inlining", feature = "templating"))]
pub fn transform_with_data(html: &str, data_json: &str) -> Result<String, crate::InkyError> {
    let data: serde_json::Value = serde_json::from_str(data_json)
        .map_err(|e| crate::InkyError::Data(format!("Invalid data JSON: {e}")))?;
    let merged = crate::templating::render_template(html, &data, false)?;
    Ok(transform_inline(&merged))
}

/// Run the build pipeline on one template: layouts, includes and custom
/// components, data merge, the Inky stylesheet, the component transform,
/// CSS inlining and cleanup. This is the pipeline of `inky build`.
///
/// `base_path` is the directory that layouts, includes, custom components
/// and linked stylesheets are looked up in. `options_json` is a JSON
/// object: the keys of [`crate::build::BuildOptions::from_json`], and
/// `data` for the merge variables.
///
/// The answer is
/// `{"ok": true, "html": "...", "warnings": [...], "components": [...]}`,
/// with `"text"` when `plain_text` is on, or
/// `{"ok": false, "error": "...", "warnings": [...]}`.
#[cfg(feature = "pipeline")]
pub fn build(
    html: &str,
    base_path: Option<&std::path::Path>,
    options_json: Option<&str>,
) -> String {
    match base_path {
        Some(base) => {
            let files = crate::include::FileIncludeResolver::new(base);
            build_with_files(html, Some(&files), options_json)
        }
        None => build_with_files(html, None, options_json),
    }
}

/// [`build`] with every file read through `files`: the layout, includes,
/// custom components and linked stylesheets, by the path the template
/// writes. A host without a file system gives the files from memory.
#[cfg(feature = "pipeline")]
pub fn build_with_files(
    html: &str,
    files: Option<&dyn crate::include::IncludeResolver>,
    options_json: Option<&str>,
) -> String {
    use crate::build::{BuildOptions, Builder};

    let fail = |message: &str, warnings: &[String]| {
        json!({ "ok": false, "error": message, "warnings": warnings }).to_string()
    };
    let value = match crate::json::parse(options_json) {
        Ok(value) => value,
        Err(message) => return fail(&message, &[]),
    };
    let options = match BuildOptions::from_json(&value) {
        Ok(options) => options,
        Err(message) => return fail(&message, &[]),
    };
    let data = Fields::of(&value)
        .ok()
        .and_then(|fields| fields.value("data"));
    // The notes about keys that are not options come first.
    let unknown = BuildOptions::unknown_keys(&value, &["data"]);
    let with_unknown = |warnings: &[String]| [unknown.as_slice(), warnings].concat();

    // A build does not validate: callers that want the findings ask for them.
    let builder = Builder::new(&options).without_validation();
    match builder.build_with_files(html, files, data) {
        Ok(built) => {
            let mut envelope = json!({
                "ok": true,
                "html": built.html,
                "warnings": with_unknown(&built.warnings),
                "components": built.components,
            });
            if let Some(css) = built.css {
                envelope["css"] = css.into();
            }
            if let Some(text) = built.plain_text {
                envelope["text"] = text.into();
            }
            envelope.to_string()
        }
        Err(e) => fail(&e.to_string(), &with_unknown(&e.warnings)),
    }
}
