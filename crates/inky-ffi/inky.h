#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Transform Inky HTML to email-safe HTML.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_transform(const char *input);

/**
 * Transform with custom column count.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_transform_with_columns(const char *input, uint32_t column_count);

/**
 * Transform Inky HTML and inline CSS from `<style>` blocks.
 * Returns the result HTML, or the original transform output if inlining fails.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_transform_inline(const char *input);

/**
 * Transform Inky HTML with MiniJinja data merge, then inline CSS.
 *
 * `data_json` must be a valid JSON C string with merge variables.
 * Missing keys render as empty strings (lenient mode).
 * Returns null if any argument is null, if `data_json` is not valid JSON,
 * if the template cannot be parsed or rendered, or if an internal error
 * occurs: a template that was not merged is never returned as the result.
 * `inky_last_error` gives the reason.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` and `data_json` must each be null or a valid null-terminated C string.
 */
char *inky_transform_with_data(const char *input, const char *data_json);

/**
 * Transform using hybrid output mode (div + MSO ghost tables).
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_transform_hybrid(const char *input);

/**
 * Migrate v1 Inky syntax to v2.
 * Returns the migrated HTML string.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_migrate(const char *input);

/**
 * Migrate v1 syntax and return a JSON string with `html`, `changes` and
 * `notes` fields. A note is something migrate left for the author to look
 * at, such as a plain `<blockquote>` that is a component in v2.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_migrate_with_details(const char *input);

/**
 * Validate an Inky template and return diagnostics as a JSON array.
 * Each entry has `severity`, `rule` and `message`, and where they are
 * known `line`, `column`, `element` (the tag as written) and `fix`.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_validate(const char *input);

/**
 * Convert HTML to plain text for multipart email.
 * Returns null if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * `input` must be null or a valid null-terminated C string.
 */
char *inky_to_plain_text(const char *input);

/**
 * Run the full build pipeline: layout/include/custom-component resolution,
 * template data merge, framework SCSS compilation and injection, component
 * transform, CSS inlining, and output cleanup — the same pipeline `inky build`
 * runs.
 *
 * `base_path` (nullable) is the directory used to resolve layouts, includes,
 * custom components, and linked SCSS/CSS. `options_json` (nullable) is a JSON
 * object. All keys are optional; unknown keys are ignored; a value of the
 * wrong kind is an error:
 *   `inline_css` (true), `framework_css` (true or "full", "components",
 *   false or "none"), `variables` (object of name: value), `fragment`
 *   (false), `components_dir` ("components"), `columns` (12), `hybrid`
 *   (false), `bulletproof_buttons` (false), `plain_text` (false) and `data`
 *   (the merge variables).
 *
 * Returns a JSON envelope:
 *   `{"ok": true, "html": "...", "warnings": [...], "components": [...]}`
 *   (+ `"text"` when `plain_text` was requested; `components` lists the
 *   components the template used, with counts), or
 *   `{"ok": false, "error": "...", "warnings": [...]}`.
 * Returns null only if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * Each pointer must be null or a valid null-terminated C string.
 */
char *inky_build(const char *input, const char *base_path, const char *options_json);

/**
 * Get the Inky version string.
 * Caller must free the returned string with inky_free().
 */
char *inky_version(void);

/**
 * Why the last call on this thread returned null: data that is not valid
 * JSON, a template that cannot be parsed, an argument that is null, or an
 * internal error. Returns null when that call did not fail.
 *
 * The reason belongs to the thread that made the call. Ask for it on the
 * same thread, before the next call that returns a result. `inky_free`,
 * `inky_version` and this function leave it as it is.
 * Caller must free the returned string with inky_free().
 */
char *inky_last_error(void);

/**
 * Free a string returned by any inky_* function.
 *
 * # Safety
 * `ptr` must be a pointer returned by one of the inky_* functions, or null.
 */
void inky_free(char *ptr);

/**
 * Validate an Inky template with options.
 *
 * `options_json` (nullable) is a JSON object: `disable` (list of rule ids
 * to turn off), `fragment` (true when the template is a part of an email,
 * which skips the rules for a whole email) and `columns` (12).
 *
 * Returns a JSON envelope: `{"ok": true, "diagnostics": [...]}` with the
 * entries of [`inky_validate`], or `{"ok": false, "error": "..."}` when the
 * options are not valid (an unknown rule id, or a value of the wrong kind).
 * Returns null only if `input` is null or an internal error occurs.
 * Caller must free the returned string with inky_free().
 *
 * # Safety
 * Each pointer must be null or a valid null-terminated C string.
 */
char *inky_validate_with_options(const char *input, const char *options_json);

/**
 * The Inky components as a JSON array: for each one its `tag`, `summary`,
 * `since` ("v1" or "v2"), `aliases`, `html_element` (the tag is also a
 * standard HTML element), `attributes` and an `example`.
 * Caller must free the returned string with inky_free().
 */
char *inky_components(void);

/**
 * The validation rules as a JSON array: for each one its `id`, `severity`,
 * `stage`, `summary`, `fix` and `whole_email` (skipped for a fragment).
 * Caller must free the returned string with inky_free().
 */
char *inky_rules(void);

/**
 * The variables of the stylesheet that the `variables` option of
 * `inky_build` can set, as a JSON array: for each one its `name`, its
 * `default` (a value, or an expression that names other variables), its
 * `group` (`Global`, `Button`, `Dark mode`) and, for some, a `description`.
 * Caller must free the returned string with inky_free().
 */
char *inky_variables(void);
