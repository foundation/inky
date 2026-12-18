export interface TransformOptions {
  /** Number of grid columns (default: 12) */
  columns?: number;
}

export interface ValidateOptions {
  /** Number of grid columns (default: 12) */
  columns?: number;
}

export interface Diagnostic {
  severity: "warning" | "error";
  rule: string;
  message: string;
}

export interface MigrateResult {
  html: string;
  changes: string[];
}

/** Transform Inky HTML into email-safe table markup. */
export function transform(html: string, options?: TransformOptions): string;

/** Transform Inky HTML and inline CSS from <style> blocks. */
export function transformInline(html: string): string;

/**
 * Merge data into a template, transform it, and inline CSS.
 * `data` is an object or a JSON string of merge variables.
 */
export function transformWithData(
  html: string,
  data: Record<string, unknown> | string
): string;

/** Transform using hybrid output (divs with MSO ghost tables). */
export function transformHybrid(html: string): string;

/** Convert HTML to plain text for the text part of a multipart email. */
export function toPlainText(html: string): string;

/** Migrate v1 Inky syntax to v2. */
export function migrate(html: string): string;

/** Migrate v1 syntax and return detailed results. */
export function migrateWithDetails(html: string): MigrateResult;

/** Validate an Inky template and return diagnostics. */
export function validate(
  html: string,
  options?: ValidateOptions
): Diagnostic[];

/** Get the Inky version. */
export function version(): string;
