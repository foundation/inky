use inky_core::migrate;
use inky_core::pipeline::{FrameworkCss, Pipeline, PipelineOptions};
use inky_core::validate::{self, ValidateOptions};
use inky_core::{Config, Inky, OutputMode};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Read a C string argument. Returns None if the pointer is null.
/// Invalid UTF-8 is replaced with U+FFFD rather than rejected.
///
/// # Safety
/// `ptr` must be null or a valid null-terminated C string.
unsafe fn arg_str(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// Run `f`, catching panics so they cannot unwind across the FFI boundary
/// (which would abort the host process). Returns null on panic.
fn ffi_result<F: FnOnce() -> String>(f: F) -> *mut c_char {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(s) => CString::new(s).unwrap_or_default().into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Transform Inky HTML to email-safe HTML.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(|| Inky::new().transform(&html))
}

/// Transform with custom column count.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform_with_columns(
    input: *const c_char,
    column_count: u32,
) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(move || {
        let config = Config {
            column_count,
            ..Default::default()
        };
        Inky::with_config(config).transform(&html)
    })
}

/// Transform Inky HTML and inline CSS from `<style>` blocks.
/// Returns the result HTML, or the original transform output if inlining fails.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform_inline(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(
        move || match Inky::new().transform_and_inline(&html, None) {
            Ok(r) => r,
            Err(_) => Inky::new().transform(&html),
        },
    )
}

/// Transform Inky HTML with MiniJinja data merge, then inline CSS.
///
/// `data_json` must be a valid JSON C string with merge variables.
/// Missing keys render as empty strings (lenient mode).
/// Returns null if any argument is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` and `data_json` must each be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform_with_data(
    input: *const c_char,
    data_json: *const c_char,
) -> *mut c_char {
    let (Some(html), Some(json_str)) = (unsafe { arg_str(input) }, unsafe { arg_str(data_json) })
    else {
        return std::ptr::null_mut();
    };
    ffi_result(move || {
        let data: serde_json::Value = serde_json::from_str(&json_str).unwrap_or_default();
        let merged = inky_core::templating::render_template(&html, &data, false)
            .unwrap_or_else(|_| html.to_string());
        match Inky::new().transform_and_inline(&merged, None) {
            Ok(r) => r,
            Err(_) => Inky::new().transform(&merged),
        }
    })
}

/// Transform using hybrid output mode (div + MSO ghost tables).
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform_hybrid(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(move || {
        let config = Config {
            output_mode: OutputMode::Hybrid,
            ..Default::default()
        };
        Inky::with_config(config).transform(&html)
    })
}

/// Migrate v1 Inky syntax to v2.
/// Returns the migrated HTML string.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_migrate(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(move || migrate::migrate(&html).html)
}

/// Migrate v1 syntax and return a JSON string with `html`, `changes` and
/// `notes` fields. A note is something migrate left for the author to look
/// at, such as a plain `<blockquote>` that is a component in v2.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_migrate_with_details(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(move || {
        let result = migrate::migrate(&html);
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
    })
}

/// Validate an Inky template and return diagnostics as a JSON array.
/// Each entry has `severity`, `rule` and `message`, and where they are
/// known `line`, `column`, `element` (the tag as written) and `fix`.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_validate(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(move || {
        let config = Config::default();
        diagnostics_to_json(&validate::validate(&html, &config))
    })
}

/// Convert HTML to plain text for multipart email.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_to_plain_text(input: *const c_char) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    ffi_result(move || inky_core::plaintext::html_to_plain_text(&html))
}

/// Options accepted by `inky_build`. All fields optional; unknown keys ignored.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct BuildOptions {
    inline_css: Option<bool>,
    /// true or "full", "components", false or "none".
    framework_css: Option<serde_json::Value>,
    /// Theme variables for the stylesheet: an object of name → value.
    variables: Option<serde_json::Value>,
    /// The template is a part of an email: no page around the output.
    fragment: bool,
    components_dir: Option<String>,
    columns: Option<u32>,
    hybrid: bool,
    bulletproof_buttons: bool,
    plain_text: bool,
    data: Option<serde_json::Value>,
}

fn error_envelope(message: &str, warnings: &[String]) -> String {
    serde_json::json!({ "ok": false, "error": message, "warnings": warnings }).to_string()
}

/// Run the full build pipeline: layout/include/custom-component resolution,
/// template data merge, framework SCSS compilation and injection, component
/// transform, CSS inlining, and output cleanup — the same pipeline `inky build`
/// runs.
///
/// `base_path` (nullable) is the directory used to resolve layouts, includes,
/// custom components, and linked SCSS/CSS. `options_json` (nullable) is a JSON
/// object; see BuildOptions for keys and defaults.
///
/// Returns a JSON envelope:
///   `{"ok": true, "html": "...", "warnings": [...], "components": [...]}`
///   (+ `"text"` when `plain_text` was requested; `components` lists the
///   components the template used, with counts), or
///   `{"ok": false, "error": "...", "warnings": [...]}`.
/// Returns null only if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// Each pointer must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_build(
    input: *const c_char,
    base_path: *const c_char,
    options_json: *const c_char,
) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    let base = unsafe { arg_str(base_path) };
    let opts_raw = unsafe { arg_str(options_json) };

    ffi_result(move || {
        let opts: BuildOptions = match opts_raw.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(s) => match serde_json::from_str(s) {
                Ok(o) => o,
                Err(e) => return error_envelope(&format!("Invalid options JSON: {}", e), &[]),
            },
            None => BuildOptions::default(),
        };

        let config = Config {
            column_count: opts.columns.unwrap_or(12),
            output_mode: if opts.hybrid {
                OutputMode::Hybrid
            } else {
                OutputMode::Table
            },
            bulletproof_buttons: opts.bulletproof_buttons,
            ..Config::default()
        };
        let framework_css = match &opts.framework_css {
            None | Some(serde_json::Value::Null) => FrameworkCss::Full,
            Some(serde_json::Value::Bool(on)) => FrameworkCss::from(*on),
            Some(serde_json::Value::String(name)) => match name.parse::<FrameworkCss>() {
                Ok(mode) => mode,
                Err(message) => return error_envelope(&message, &[]),
            },
            Some(_) => {
                return error_envelope(
                    "framework_css must be true, false, \"full\", \"components\" or \"none\"",
                    &[],
                )
            }
        };
        let variables = match &opts.variables {
            None | Some(serde_json::Value::Null) => Vec::new(),
            // A language with one array type sends an empty list for "none"
            Some(serde_json::Value::Array(list)) if list.is_empty() => Vec::new(),
            Some(serde_json::Value::Object(map)) => {
                let mut variables = Vec::with_capacity(map.len());
                for (name, value) in map {
                    let value = match value {
                        serde_json::Value::String(text) => text.clone(),
                        serde_json::Value::Number(number) => number.to_string(),
                        _ => {
                            return error_envelope(
                                &format!(
                                    "Value of variable '{}' must be a string or a number",
                                    name
                                ),
                                &[],
                            )
                        }
                    };
                    variables.push((name.clone(), value));
                }
                variables
            }
            Some(_) => return error_envelope("variables must be an object of name: value", &[]),
        };
        let components = inky_core::catalog::usage(&html, &config);
        let pipeline_options = PipelineOptions {
            inline_css: opts.inline_css.unwrap_or(true),
            framework_css,
            variables,
            fragment: opts.fragment,
            components_dir: opts
                .components_dir
                .unwrap_or_else(|| "components".to_string()),
        };

        let pipeline = Pipeline::new(config, pipeline_options);
        match pipeline.process(
            &html,
            base.as_deref().map(std::path::Path::new),
            opts.data.as_ref(),
        ) {
            Ok(processed) => {
                let mut envelope = serde_json::json!({
                    "ok": true,
                    "html": processed.html,
                    "warnings": processed.warnings,
                    "components": components,
                });
                if opts.plain_text {
                    let text = inky_core::plaintext::html_to_plain_text(
                        envelope["html"].as_str().unwrap_or_default(),
                    );
                    envelope["text"] = serde_json::Value::String(text);
                }
                envelope.to_string()
            }
            Err(e) => error_envelope(&e.to_string(), &e.warnings),
        }
    })
}

/// Get the Inky version string.
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION"))
        .unwrap_or_default()
        .into_raw()
}

/// Free a string returned by any inky_* function.
///
/// # Safety
/// `ptr` must be a pointer returned by one of the inky_* functions, or null.
#[no_mangle]
pub unsafe extern "C" fn inky_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            drop(CString::from_raw(ptr));
        }
    }
}

fn diagnostics_to_json(diagnostics: &[validate::Diagnostic]) -> String {
    serde_json::to_string(diagnostics).unwrap_or_else(|_| "[]".to_string())
}

/// Options for [`inky_validate_with_options`], as a JSON object.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct ValidateRequest {
    /// Rule ids to turn off (see [`inky_rules`]).
    disable: Vec<String>,
    /// The template is a part of an email: skip the rules for a whole email.
    fragment: bool,
    /// Number of columns in the grid (12).
    columns: Option<u32>,
}

/// Validate an Inky template with options.
///
/// `options_json` (nullable) is a JSON object: `disable` (list of rule ids
/// to turn off), `fragment` (true when the template is a part of an email,
/// which skips the rules for a whole email) and `columns` (12).
///
/// Returns a JSON envelope: `{"ok": true, "diagnostics": [...]}` with the
/// entries of [`inky_validate`], or `{"ok": false, "error": "..."}` when the
/// options are not valid (an unknown rule id, for example).
/// Returns null only if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// Each pointer must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_validate_with_options(
    input: *const c_char,
    options_json: *const c_char,
) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return std::ptr::null_mut();
    };
    let opts_raw = unsafe { arg_str(options_json) };

    ffi_result(move || {
        let fail =
            |message: String| serde_json::json!({ "ok": false, "error": message }).to_string();
        let request: ValidateRequest = match opts_raw.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(s) => match serde_json::from_str(s) {
                Ok(request) => request,
                Err(e) => return fail(format!("Invalid options JSON: {}", e)),
            },
            None => ValidateRequest::default(),
        };
        if let Some(unknown) = request
            .disable
            .iter()
            .find(|id| validate::rule(id).is_none())
        {
            return fail(format!("Unknown validation rule '{}'", unknown));
        }
        let config = Config {
            column_count: request.columns.unwrap_or(12),
            ..Config::default()
        };
        let options = ValidateOptions {
            disabled: request.disable,
            fragment: request.fragment,
        };
        let diagnostics = validate::validate_with(&html, &config, &options);
        serde_json::json!({ "ok": true, "diagnostics": diagnostics }).to_string()
    })
}

/// The Inky components as a JSON array: for each one its `tag`, `summary`,
/// `since` ("v1" or "v2"), `aliases`, `html_element` (the tag is also a
/// standard HTML element), `attributes` and an `example`.
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_components() -> *mut c_char {
    ffi_result(|| {
        serde_json::to_string(&inky_core::catalog::components(&Config::default()))
            .unwrap_or_else(|_| "[]".to_string())
    })
}

/// The validation rules as a JSON array: for each one its `id`, `severity`,
/// `stage`, `summary`, `fix` and `whole_email` (skipped for a fragment).
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_rules() -> *mut c_char {
    ffi_result(|| serde_json::to_string(validate::rules()).unwrap_or_else(|_| "[]".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_input_returns_null() {
        let out = unsafe { inky_transform(std::ptr::null()) };
        assert!(out.is_null());
        let out = unsafe { inky_transform_with_data(std::ptr::null(), std::ptr::null()) };
        assert!(out.is_null());
    }

    #[test]
    fn panic_is_caught_and_returns_null() {
        let out = ffi_result(|| panic!("boom"));
        assert!(out.is_null());
    }

    #[test]
    fn transform_round_trip_and_free() {
        let input = CString::new(r#"<button href="https://x.com">Go</button>"#).unwrap();
        let out = unsafe { inky_transform(input.as_ptr()) };
        assert!(!out.is_null());
        let s = unsafe { CStr::from_ptr(out) }.to_str().unwrap();
        assert!(s.contains("https://x.com"));
        unsafe { inky_free(out) };
    }

    fn call_build(html: &str, base: Option<&str>, opts: Option<&str>) -> serde_json::Value {
        let html_c = CString::new(html).unwrap();
        let base_c = base.map(|s| CString::new(s).unwrap());
        let opts_c = opts.map(|s| CString::new(s).unwrap());
        let ptr = unsafe {
            inky_build(
                html_c.as_ptr(),
                base_c.as_ref().map_or(std::ptr::null(), |c| c.as_ptr()),
                opts_c.as_ref().map_or(std::ptr::null(), |c| c.as_ptr()),
            )
        };
        assert!(!ptr.is_null(), "inky_build returned null");
        let s = unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned();
        unsafe { inky_free(ptr) };
        serde_json::from_str(&s).expect("envelope is not valid JSON")
    }

    #[test]
    fn build_success_envelope() {
        let env = call_build(
            r#"<button href="https://x.dev">Go</button>"#,
            None,
            Some(r#"{"framework_css": false, "inline_css": false}"#),
        );
        assert_eq!(env["ok"], true);
        assert!(env["html"].as_str().unwrap().contains(r#"class="button""#));
        assert!(env["warnings"].as_array().unwrap().is_empty());
        assert!(env.get("text").is_none());
    }

    #[test]
    fn build_with_data_and_plain_text() {
        let env = call_build(
            "<p>Hi {{ name }}</p>",
            None,
            Some(
                r#"{"framework_css": false, "inline_css": false, "plain_text": true, "data": {"name": "Joe"}}"#,
            ),
        );
        assert_eq!(env["ok"], true);
        assert!(env["html"].as_str().unwrap().contains("Hi Joe"));
        assert!(env["text"].as_str().unwrap().contains("Hi Joe"));
    }

    #[test]
    fn build_error_envelope_with_prefix() {
        let dir = std::env::temp_dir().join("inky-ffi-build-err");
        std::fs::create_dir_all(&dir).unwrap();
        let env = call_build(
            r#"<layout src="nope.html"><p>x</p></layout>"#,
            Some(dir.to_str().unwrap()),
            None,
        );
        assert_eq!(env["ok"], false);
        assert!(env["error"]
            .as_str()
            .unwrap()
            .starts_with("Failed to load layout 'nope.html'"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn build_error_envelope_carries_warnings() {
        let dir = std::env::temp_dir().join("inky-ffi-build-warn");
        std::fs::create_dir_all(&dir).unwrap();
        let env = call_build(
            r#"<link rel="stylesheet" href="nope.scss"><style type="text/scss">$broken: {</style><p>x</p>"#,
            Some(dir.to_str().unwrap()),
            None,
        );
        assert_eq!(env["ok"], false);
        assert!(env["error"]
            .as_str()
            .unwrap()
            .starts_with("SCSS compilation failed:"));
        let warnings = env["warnings"].as_array().unwrap();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].as_str().unwrap().contains("nope.scss"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn build_invalid_options_is_envelope_not_null() {
        let env = call_build("<p>x</p>", None, Some("{not json"));
        assert_eq!(env["ok"], false);
        assert!(env["error"]
            .as_str()
            .unwrap()
            .starts_with("Invalid options JSON:"));
    }

    #[test]
    fn build_null_input_returns_null() {
        let ptr = unsafe { inky_build(std::ptr::null(), std::ptr::null(), std::ptr::null()) };
        assert!(ptr.is_null());
    }

    #[test]
    fn build_hybrid_and_columns_options() {
        let env = call_build(
            "<row><column>A</column><column>B</column></row>",
            None,
            Some(r#"{"framework_css": false, "inline_css": false, "hybrid": true, "columns": 12}"#),
        );
        assert_eq!(env["ok"], true);
        assert!(env["html"].as_str().unwrap().contains("<!--[if mso]>"));
    }

    fn json_of(ptr: *mut c_char) -> serde_json::Value {
        assert!(!ptr.is_null(), "returned null");
        let s = unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned();
        unsafe { inky_free(ptr) };
        serde_json::from_str(&s).expect("not valid JSON")
    }

    fn call_validate(html: &str, opts: Option<&str>) -> serde_json::Value {
        let html_c = CString::new(html).unwrap();
        let opts_c = opts.map(|s| CString::new(s).unwrap());
        json_of(unsafe {
            inky_validate_with_options(
                html_c.as_ptr(),
                opts_c.as_ref().map_or(std::ptr::null(), |c| c.as_ptr()),
            )
        })
    }

    #[test]
    fn build_a_fragment_with_the_components_stylesheet_and_a_theme() {
        let env = call_build(
            r#"<p>Hi</p><button href="https://x.dev">Go</button>"#,
            None,
            Some(
                r##"{"framework_css": "components", "fragment": true, "variables": {"primary-color": "#F97318"}}"##,
            ),
        );
        assert_eq!(env["ok"], true, "{env}");
        let html = env["html"].as_str().unwrap();
        assert!(!html.contains("<html") && !html.contains("<body"), "{html}");
        assert!(html.starts_with("<p>Hi</p>"), "{html}");
        assert!(html.to_lowercase().contains("background:#f97318"), "{html}");
    }

    #[test]
    fn build_reports_the_components_it_used() {
        let env = call_build(
            r#"<callout>A</callout><callout>B</callout><blockquote>Q</blockquote>"#,
            None,
            Some(r#"{"framework_css": false, "inline_css": false}"#),
        );
        assert_eq!(
            env["components"],
            serde_json::json!([
                {"tag": "callout", "count": 2, "html_element": false},
                {"tag": "blockquote", "count": 1, "html_element": true},
            ])
        );
    }

    #[test]
    fn build_refuses_a_variable_that_is_not_a_plain_value() {
        let env = call_build(
            "<p>x</p>",
            None,
            Some(r#"{"variables": {"primary-color": "red; @import 'x'"}}"#),
        );
        assert_eq!(env["ok"], false);
        assert!(env["error"].as_str().unwrap().contains("primary-color"));
    }

    #[test]
    fn build_accepts_an_empty_list_of_variables() {
        // An empty PHP array is encoded as a JSON list
        let env = call_build("<p>x</p>", None, Some(r#"{"variables": []}"#));
        assert_eq!(env["ok"], true, "{env}");
    }

    #[test]
    fn build_refuses_an_unknown_stylesheet_mode() {
        let env = call_build("<p>x</p>", None, Some(r#"{"framework_css": "tiny"}"#));
        assert_eq!(env["ok"], false);
        assert!(env["error"].as_str().unwrap().contains("tiny"));
    }

    #[test]
    fn validate_gives_the_place_and_the_fix() {
        let html =
            CString::new("<container>\n<img src=\"a.png\" width=\"10\">\n</container>").unwrap();
        let diagnostics = json_of(unsafe { inky_validate(html.as_ptr()) });
        let alt = diagnostics
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["rule"] == "missing-alt")
            .expect("missing-alt");
        assert_eq!(alt["severity"], "warning");
        assert_eq!(alt["line"], 2);
        assert_eq!(alt["column"], 1);
        assert!(alt["element"].as_str().unwrap().starts_with("<img"));
        assert!(alt["fix"].as_str().unwrap().contains("alt"));
    }

    #[test]
    fn validate_with_options_skips_rules() {
        let html = r#"<callout><img src="a.png" width="10"></callout>"#;
        let all = call_validate(html, None);
        assert_eq!(all["ok"], true);
        let rules = |env: &serde_json::Value| -> Vec<String> {
            env["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| d["rule"].as_str().unwrap().to_string())
                .collect()
        };
        assert!(rules(&all).contains(&"missing-container".to_string()));
        assert!(rules(&all).contains(&"missing-alt".to_string()));

        let some = call_validate(
            html,
            Some(r#"{"fragment": true, "disable": ["missing-alt"]}"#),
        );
        assert_eq!(some["ok"], true);
        assert!(!rules(&some).contains(&"missing-container".to_string()));
        assert!(!rules(&some).contains(&"missing-alt".to_string()));
    }

    #[test]
    fn validate_with_options_refuses_an_unknown_rule() {
        let env = call_validate("<p>x</p>", Some(r#"{"disable": ["nope"]}"#));
        assert_eq!(env["ok"], false);
        assert!(env["error"].as_str().unwrap().contains("nope"));
    }

    #[test]
    fn components_and_rules_are_listed() {
        let components = json_of(inky_components());
        let button = components
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["tag"] == "button")
            .expect("button");
        assert_eq!(button["html_element"], true);
        assert!(button["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["name"] == "href"));

        let rules = json_of(inky_rules());
        assert!(rules
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == "missing-alt" && r["severity"] == "warning"));
    }

    #[test]
    fn migrate_details_carry_the_notes() {
        let html = CString::new("<columns><blockquote>Q</blockquote></columns>").unwrap();
        let details = json_of(unsafe { inky_migrate_with_details(html.as_ptr()) });
        assert!(details["html"].as_str().unwrap().contains("<column>"));
        assert_eq!(details["changes"].as_array().unwrap().len(), 1);
        assert!(details["notes"][0]
            .as_str()
            .unwrap()
            .contains("<blockquote>"));
    }
}
