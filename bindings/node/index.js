/**
 * Inky — Transform email templates into email-safe HTML
 *
 * This is a thin wrapper around the Rust WASM module (./inky.js).
 * Build that module first: bin/build-node.sh
 */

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
 * @returns {{ html: string, changes: string[] }} Migration result with list of changes
 */
function migrateWithDetails(html) {
  return JSON.parse(wasm.migrate_with_details(html));
}

/**
 * Validate an Inky template.
 * @param {string} html - Inky template HTML
 * @param {object} [options] - Options
 * @param {number} [options.columns=12] - Number of grid columns
 * @returns {Array<{ severity: string, rule: string, message: string }>} Diagnostics
 */
function validate(html, options = {}) {
  const columns = options.columns || 12;
  if (columns !== 12) {
    return JSON.parse(wasm.validate_with_config(html, columns));
  }
  return JSON.parse(wasm.validate(html));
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
  version,
};
