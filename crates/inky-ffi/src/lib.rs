//! The C library. Each function reads its arguments, calls `inky_core` and
//! hands back a string that the caller frees with `inky_free`. What a
//! function does is in `inky_core`: the WebAssembly module calls the same
//! code, so every language gets the same answer.

use inky_core::{api, migrate, Config, Inky, OutputMode};
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    /// Why the last call on this thread gave no result. See [`inky_last_error`].
    static LAST_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Give no result, and keep the reason for [`inky_last_error`].
fn fail(reason: impl Into<String>) -> *mut c_char {
    LAST_ERROR.with(|last| *last.borrow_mut() = Some(reason.into()));
    std::ptr::null_mut()
}

/// What a panic said.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    if let Some(text) = payload.downcast_ref::<&str>() {
        text
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text
    } else {
        "no message"
    }
}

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
/// (which would abort the host process). Returns null on panic, and when
/// `f` fails: [`inky_last_error`] then gives the reason. A call that works
/// clears the reason of an earlier one.
fn ffi_try<F: FnOnce() -> Result<String, String>>(f: F) -> *mut c_char {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(s)) => {
            LAST_ERROR.with(|last| *last.borrow_mut() = None);
            CString::new(s).unwrap_or_default().into_raw()
        }
        Ok(Err(reason)) => fail(reason),
        Err(payload) => fail(format!("internal error: {}", panic_message(&*payload))),
    }
}

/// [`ffi_try`] for a function that always has an answer.
fn ffi_result<F: FnOnce() -> String>(f: F) -> *mut c_char {
    ffi_try(|| Ok(f()))
}

/// Read the template in `input` and answer with `f` of it. Null if `input`
/// is null.
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
unsafe fn with_input<F: FnOnce(&str) -> String>(input: *const c_char, f: F) -> *mut c_char {
    match unsafe { arg_str(input) } {
        Some(html) => ffi_result(move || f(&html)),
        None => fail("input is null"),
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
    unsafe { with_input(input, |html| Inky::new().transform(html)) }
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
    unsafe {
        with_input(input, |html| {
            let config = Config {
                column_count,
                ..Default::default()
            };
            Inky::with_config(config).transform(html)
        })
    }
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
    unsafe { with_input(input, api::transform_inline) }
}

/// Transform Inky HTML with MiniJinja data merge, then inline CSS.
///
/// `data_json` must be a valid JSON C string with merge variables.
/// Missing keys render as empty strings (lenient mode).
/// Returns null if any argument is null, if `data_json` is not valid JSON,
/// if the template cannot be parsed or rendered, or if an internal error
/// occurs: a template that was not merged is never returned as the result.
/// `inky_last_error` gives the reason.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` and `data_json` must each be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform_with_data(
    input: *const c_char,
    data_json: *const c_char,
) -> *mut c_char {
    let Some(html) = (unsafe { arg_str(input) }) else {
        return fail("input is null");
    };
    let Some(data) = (unsafe { arg_str(data_json) }) else {
        return fail("data_json is null");
    };
    ffi_try(move || api::transform_with_data(&html, &data).map_err(|e| e.to_string()))
}

/// Transform using hybrid output mode (div + MSO ghost tables).
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_transform_hybrid(input: *const c_char) -> *mut c_char {
    unsafe {
        with_input(input, |html| {
            let config = Config {
                output_mode: OutputMode::Hybrid,
                ..Default::default()
            };
            Inky::with_config(config).transform(html)
        })
    }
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
    unsafe { with_input(input, |html| migrate::migrate(html).html) }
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
    unsafe { with_input(input, api::migrate_with_details) }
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
    unsafe { with_input(input, |html| api::validate(html, None)) }
}

/// Convert HTML to plain text for multipart email.
/// Returns null if `input` is null or an internal error occurs.
/// Caller must free the returned string with inky_free().
///
/// # Safety
/// `input` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn inky_to_plain_text(input: *const c_char) -> *mut c_char {
    unsafe { with_input(input, inky_core::plaintext::html_to_plain_text) }
}

/// Run the full build pipeline: layout/include/custom-component resolution,
/// template data merge, framework SCSS compilation and injection, component
/// transform, CSS inlining, and output cleanup — the same pipeline `inky build`
/// runs.
///
/// `base_path` (nullable) is the directory used to resolve layouts, includes,
/// custom components, and linked SCSS/CSS. `options_json` (nullable) is a JSON
/// object. All keys are optional; unknown keys are ignored; a value of the
/// wrong kind is an error:
///   `inline_css` (true), `framework_css` (true or "full", "components",
///   false or "none"), `variables` (object of name: value), `fragment`
///   (false), `components_dir` ("components"), `columns` (12), `hybrid`
///   (false), `bulletproof_buttons` (false), `plain_text` (false) and `data`
///   (the merge variables).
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
    let base = unsafe { arg_str(base_path) };
    let options = unsafe { arg_str(options_json) };
    unsafe {
        with_input(input, |html| {
            let base = base.as_deref().map(std::path::Path::new);
            api::build(html, base, options.as_deref())
        })
    }
}

/// Get the Inky version string.
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION"))
        .unwrap_or_default()
        .into_raw()
}

/// Why the last call on this thread returned null: data that is not valid
/// JSON, a template that cannot be parsed, an argument that is null, or an
/// internal error. Returns null when that call did not fail.
///
/// The reason belongs to the thread that made the call. Ask for it on the
/// same thread, before the next call that returns a result. `inky_free`,
/// `inky_version` and this function leave it as it is.
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_last_error() -> *mut c_char {
    match LAST_ERROR.with(|last| last.borrow().clone()) {
        Some(reason) => CString::new(reason).unwrap_or_default().into_raw(),
        None => std::ptr::null_mut(),
    }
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

/// Validate an Inky template with options.
///
/// `options_json` (nullable) is a JSON object: `disable` (list of rule ids
/// to turn off), `fragment` (true when the template is a part of an email,
/// which skips the rules for a whole email) and `columns` (12).
///
/// Returns a JSON envelope: `{"ok": true, "diagnostics": [...]}` with the
/// entries of [`inky_validate`], or `{"ok": false, "error": "..."}` when the
/// options are not valid (an unknown rule id, or a value of the wrong kind).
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
    let options = unsafe { arg_str(options_json) };
    unsafe {
        with_input(input, |html| {
            api::validate_with_options(html, options.as_deref())
        })
    }
}

/// The Inky components as a JSON array: for each one its `tag`, `summary`,
/// `since` ("v1" or "v2"), `aliases`, `html_element` (the tag is also a
/// standard HTML element), `attributes` and an `example`.
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_components() -> *mut c_char {
    ffi_result(api::components)
}

/// The validation rules as a JSON array: for each one its `id`, `severity`,
/// `stage`, `summary`, `fix` and `whole_email` (skipped for a fragment).
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_rules() -> *mut c_char {
    ffi_result(api::rules)
}

/// The variables of the stylesheet that the `variables` option of
/// `inky_build` can set, as a JSON array: for each one its `name`, its
/// `default` (a value, or an expression that names other variables), its
/// `group` (`Global`, `Button`, `Dark mode`) and, for some, a `description`.
/// Caller must free the returned string with inky_free().
#[no_mangle]
pub extern "C" fn inky_variables() -> *mut c_char {
    ffi_result(api::variables)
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

    fn call_merge(html: &str, data: &str) -> *mut c_char {
        let html = CString::new(html).unwrap();
        let data = CString::new(data).unwrap();
        unsafe { inky_transform_with_data(html.as_ptr(), data.as_ptr()) }
    }

    #[test]
    fn data_is_merged_into_the_template() {
        let out = call_merge("<p>Hi {{ name }}</p>", r#"{"name": "Ada"}"#);
        assert!(!out.is_null());
        let html = unsafe { CStr::from_ptr(out) }.to_str().unwrap().to_string();
        unsafe { inky_free(out) };
        assert!(html.contains("<p>Hi Ada</p>"), "{html}");
    }

    #[test]
    fn data_that_is_not_json_returns_null() {
        // An email with its blanks not filled in must not come back as if
        // it were finished: the wrappers turn null into an exception.
        assert!(call_merge("<p>Hi {{ name }}</p>", "{not json").is_null());
    }

    #[test]
    fn a_template_that_does_not_parse_returns_null() {
        assert!(call_merge("<p>{% if %}</p>", "{}").is_null());
    }

    // --- inky_last_error ---

    /// The reason of the last failure on this thread, and nothing if there is none.
    fn last_error() -> Option<String> {
        let ptr = inky_last_error();
        if ptr.is_null() {
            return None;
        }
        let message = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string();
        unsafe { inky_free(ptr) };
        Some(message)
    }

    #[test]
    fn the_last_error_says_why_the_data_could_not_be_merged() {
        assert!(call_merge("<p>Hi {{ name }}</p>", "{not json").is_null());
        let reason = last_error().expect("a reason");
        assert!(reason.starts_with("Invalid data JSON:"), "{reason}");
    }

    #[test]
    fn the_last_error_says_what_is_wrong_with_the_template() {
        assert!(call_merge("<p>{% if %}</p>", "{}").is_null());
        let reason = last_error().expect("a reason");
        assert!(reason.starts_with("Template parse error:"), "{reason}");
    }

    #[test]
    fn the_last_error_names_an_argument_that_is_null() {
        assert!(unsafe { inky_transform(std::ptr::null()) }.is_null());
        assert_eq!(last_error().as_deref(), Some("input is null"));

        let html = CString::new("<p>x</p>").unwrap();
        let out = unsafe { inky_transform_with_data(html.as_ptr(), std::ptr::null()) };
        assert!(out.is_null());
        assert_eq!(last_error().as_deref(), Some("data_json is null"));
    }

    #[test]
    fn the_last_error_of_a_panic_is_its_message() {
        assert!(ffi_result(|| panic!("boom")).is_null());
        assert_eq!(last_error().as_deref(), Some("internal error: boom"));
    }

    #[test]
    fn a_call_that_works_clears_the_last_error() {
        assert!(call_merge("<p>x</p>", "{not json").is_null());
        let out = call_merge("<p>x</p>", "{}");
        assert!(!out.is_null());
        unsafe { inky_free(out) };
        assert_eq!(last_error(), None);
    }

    #[test]
    fn reading_and_freeing_keep_the_last_error() {
        assert!(call_merge("<p>x</p>", "{not json").is_null());
        let first = last_error();
        assert!(first.is_some());
        assert_eq!(last_error(), first);
        let version = inky_version();
        unsafe { inky_free(version) };
        assert_eq!(last_error(), first);
    }

    #[test]
    fn the_last_error_belongs_to_its_thread() {
        assert!(call_merge("<p>x</p>", "{not json").is_null());
        let other = std::thread::spawn(last_error).join().unwrap();
        assert_eq!(other, None);
        assert!(last_error().is_some());
    }

    #[test]
    fn validate_with_options_refuses_a_column_count_of_zero() {
        let env = call_validate("<p>x</p>", Some(r#"{"columns": 0}"#));
        assert_eq!(env["ok"], false);
        assert!(env["error"].as_str().unwrap().contains("columns"));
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
    fn variables_are_listed() {
        let variables = json_of(inky_variables());
        let names: Vec<&str> = variables
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"primary-color"), "{names:?}");
        assert!(names.contains(&"dark-font-color"), "{names:?}");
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
