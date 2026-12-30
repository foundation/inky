/**
 * Inky — Transform email templates into email-safe HTML
 *
 * This is a thin wrapper around the Rust WASM module (./inky.js).
 * Build that module first: bin/build-node.sh
 */

const fs = require("node:fs");
const path = require("node:path");

let wasm;

try {
  wasm = require("./inky");
} catch (e) {
  throw new Error(
    "Inky WASM module not found. Build it with bin/build-node.sh from the repository root.\n" +
      e.message
  );
}

/**
 * Transform Inky HTML into email-safe table markup.
 * @param {string} html - Inky template HTML
 * @param {object} [options] - Options
 * @param {number} [options.columns=12] - Number of grid columns
 * @returns {string} Transformed HTML
 */
function transform(html, options = {}) {
  const columns = options.columns || 12;
  if (columns !== 12) {
    return wasm.transform_with_config(html, columns);
  }
  return wasm.transform(html);
}

/**
 * Transform Inky HTML and inline CSS from <style> blocks.
 * @param {string} html - Inky template HTML with <style> blocks
 * @returns {string} Transformed HTML with CSS inlined
 */
function transformInline(html) {
  return wasm.transform_inline(html);
}

/**
 * Merge data into a template, transform it, and inline CSS.
 * @param {string} html - Inky template HTML with MiniJinja placeholders
 * @param {object|string} data - Merge variables, as an object or a JSON string
 * @returns {string} Transformed HTML with data merged and CSS inlined
 * @throws {Error} When the data is not valid JSON, or the template cannot be parsed or rendered
 */
function transformWithData(html, data) {
  const json = typeof data === "string" ? data : JSON.stringify(data);
  return wasm.transform_with_data(html, json);
}

/**
 * Transform using hybrid output (divs with MSO ghost tables).
 * @param {string} html - Inky template HTML
 * @returns {string} Transformed HTML
 */
function transformHybrid(html) {
  return wasm.transform_hybrid(html);
}

/**
 * Convert HTML to plain text for the text part of a multipart email.
 * @param {string} html - HTML to convert
 * @returns {string} Plain text
 */
function toPlainText(html) {
  return wasm.to_plain_text(html);
}

/**
 * Migrate v1 Inky syntax to v2.
 * @param {string} html - v1 Inky template HTML
 * @returns {string} Migrated v2 HTML
 */
function migrate(html) {
  return wasm.migrate(html);
}

/**
 * Migrate v1 syntax and return detailed results.
 * @param {string} html - v1 Inky template HTML
 * @returns {{ html: string, changes: string[], notes: string[] }} Migration
 *   result. A note is something migrate left for you to look at, such as a
 *   plain <blockquote> that is a component in v2.
 */
function migrateWithDetails(html) {
  return JSON.parse(wasm.migrate_with_details(html));
}

/**
 * Validate an Inky template.
 * @param {string} html - Inky template HTML
 * @param {object} [options] - Options
 * @param {number} [options.columns=12] - Number of grid columns
 * @param {string[]} [options.disable] - Rule ids to turn off (see rules())
 * @param {boolean} [options.fragment=false] - The template is a part of an
 *   email: skip the rules for a whole email
 * @returns {Array<{ severity: string, rule: string, message: string,
 *   line?: number, column?: number, element?: string, fix?: string }>} Diagnostics
 * @throws {Error} When an option is not valid, such as an unknown rule id
 */
function validate(html, options = {}) {
  const result = JSON.parse(
    wasm.validate_with_options(
      html,
      JSON.stringify({
        columns: options.columns || 12,
        disable: options.disable || [],
        fragment: Boolean(options.fragment),
      })
    )
  );
  if (!result.ok) {
    throw new Error(result.error);
  }
  return result.diagnostics;
}

/**
 * The Inky components: what each is for, its attributes and an example.
 * @returns {Array<{ tag: string, summary: string, since: string,
 *   aliases: string[], html_element: boolean,
 *   attributes: Array<{ name: string, default?: string, description: string }>,
 *   example: string }>}
 */
function components() {
  return JSON.parse(wasm.components());
}

/**
 * The components a template uses, in the order they first appear.
 * `html_element` marks a tag that is also a standard HTML element.
 * @param {string} html - Inky template HTML
 * @returns {Array<{ tag: string, count: number, html_element: boolean }>}
 */
function componentsUsed(html) {
  return JSON.parse(wasm.components_used(html));
}

/**
 * The validation rules: what each checks and how to fix it.
 * @returns {Array<{ id: string, severity: string, stage: string,
 *   summary: string, fix: string, whole_email: boolean }>}
 */
function rules() {
  return JSON.parse(wasm.rules());
}

/**
 * The variables of the stylesheet that the `variables` option of build()
 * can set, in the order of the stylesheet.
 * @returns {Array<{ name: string, default: string, group: string,
 *   description?: string }>}
 */
function variables() {
  return JSON.parse(wasm.variables());
}

/**
 * The function that gives a build its files: from a `files` object, from the
 * directory `basePath`, or nothing when a build reads no files.
 */
function fileReader(options) {
  const { files, basePath } = options;
  if (files != null && basePath != null && basePath !== "") {
    throw new TypeError("build takes files or basePath, not both");
  }
  if (files != null) {
    // "partials/../nav.inky" and "./nav.inky" name the same file as "nav.inky".
    const byPath = new Map(Object.entries(files).map(([name, content]) => [path.posix.normalize(name), content]));
    return (name) => {
      const content = byPath.get(path.posix.normalize(name));
      // No entry means no such file. Bytes are read as UTF-8 text.
      if (content == null) return undefined;
      return content instanceof Uint8Array ? Buffer.from(content).toString("utf8") : String(content);
    };
  }
  if (basePath != null && basePath !== "") {
    return (name) => fs.readFileSync(path.resolve(basePath, name), "utf8");
  }
  return undefined;
}

/**
 * Run the build pipeline of `inky build` on one template: layout, includes
 * and custom components, data merge, the Inky stylesheet, the component
 * transform, CSS inlining and cleanup.
 *
 * The template's files come from `basePath` (a directory on disk) or from
 * `files` (an object of path to content). Every path is as the template
 * writes it, relative to that directory. A custom component `<ink-card>` is
 * the file `components/card.inky`.
 *
 * @param {string} html - Inky template HTML
 * @param {object} [options] - `basePath` or `files`, and the build options:
 *   `inline_css`, `framework_css`, `variables`, `fragment`, `components_dir`,
 *   `columns`, `hybrid`, `bulletproof_buttons`, `plain_text`, `separate_css`,
 *   `trim_css` and `data`. An option that Inky does not know is a warning.
 * @returns {{ html: string, text?: string, css?: string, warnings: string[],
 *   components: Array<{ tag: string, count: number, html_element: boolean }> }}
 * @throws {Error} When the build fails. The error has `warnings`: the notes
 *   collected before the failure.
 */
function build(html, options = {}) {
  const { files, basePath, ...buildOptions } = options;
  const result = JSON.parse(wasm.build(html, JSON.stringify(buildOptions), fileReader({ files, basePath })));
  if (!result.ok) {
    const error = new Error(result.error);
    error.warnings = result.warnings || [];
    throw error;
  }
  const built = { html: result.html, warnings: result.warnings, components: result.components };
  if (result.text !== undefined) {
    built.text = result.text;
  }
  if (result.css !== undefined) {
    built.css = result.css;
  }
  return built;
}

/**
 * Get the Inky version.
 * @returns {string}
 */
function version() {
  return wasm.version();
}

module.exports = {
  transform,
  transformInline,
  transformWithData,
  transformHybrid,
  toPlainText,
  migrate,
  migrateWithDetails,
  validate,
  components,
  componentsUsed,
  rules,
  variables,
  version,
  build,
};
