export interface TransformOptions {
  /** Number of grid columns (default: 12) */
  columns?: number;
}

export interface ValidateOptions {
  /** Number of grid columns (default: 12) */
  columns?: number;
  /** Rule ids to turn off (see rules()) */
  disable?: string[];
  /** The template is a part of an email: skip the rules for a whole email */
  fragment?: boolean;
}

export interface Diagnostic {
  severity: "warning" | "error";
  rule: string;
  message: string;
  /** Line of the element in the template, from 1 */
  line?: number;
  /** Column of the element in its line, from 1 */
  column?: number;
  /** The tag as written in the template */
  element?: string;
  /** What to change */
  fix?: string;
}

export interface MigrateResult {
  html: string;
  changes: string[];
  /** Things migrate left for you to look at */
  notes: string[];
}

export interface ComponentAttribute {
  name: string;
  /** The value used when the attribute is left out */
  default?: string;
  description: string;
  /** "color" when the attribute takes a CSS color */
  value?: "color";
  /** The words the attribute takes, when it takes one of a few: ["xs", "sm", "md", "lg"] */
  values?: string[];
}

export interface ComponentInfo {
  tag: string;
  summary: string;
  /** "v1" when Inky v1 has the component too, "v2" when it is new */
  since: "v1" | "v2";
  /** Other names Inky accepts for the tag */
  aliases: string[];
  /** The tag is also a standard HTML element; wrap a plain one in <raw> */
  html_element: boolean;
  attributes: ComponentAttribute[];
  example: string;
}

export interface ComponentUse {
  tag: string;
  count: number;
  html_element: boolean;
}

export interface BuildOptions {
  /** A directory on disk that the template's files are read from. */
  basePath?: string;
  /** The template's files, as path to content. Not together with `basePath`. */
  files?: Record<string, string | Uint8Array>;
  /** Merge variables for the template. */
  data?: Record<string, unknown>;
  inline_css?: boolean;
  /** `true` or `"full"`, `"components"`, `false` or `"none"`. */
  framework_css?: boolean | "full" | "components" | "none";
  /** Theme variables for the stylesheet, as plain values. */
  variables?: Record<string, string>;
  /** The template is a part of an email: no `<html>`, `<head>` or `<body>`. */
  fragment?: boolean;
  components_dir?: string;
  columns?: number;
  hybrid?: boolean;
  bulletproof_buttons?: boolean;
  /** Also give the plain text version, as `text`. */
  plain_text?: boolean;
  /** Take the `<style>` blocks out of the HTML and give their CSS as `css`. */
  separate_css?: boolean;
  /** Leave out the stylesheet rules for classes the email does not use. */
  trim_css?: boolean;
}

export interface BuildResult {
  html: string;
  /** The plain text version, when `plain_text` is on. */
  text?: string;
  /** The CSS that inlining left over, when `separate_css` is on. */
  css?: string;
  /** Notes that did not stop the build, such as an option Inky does not know. */
  warnings: string[];
  components: ComponentUse[];
}

/** What `build` throws: an `Error` with the notes collected before the failure. */
export interface BuildError extends Error {
  warnings: string[];
}

export interface VariableInfo {
  /** The name, without the `$` */
  name: string;
  /** The default as the stylesheet writes it: a value, or an expression that names other variables */
  default: string;
  /** The part of the stylesheet: "Global", "Button", "Dark mode" */
  group: string;
  description?: string;
}

export interface RuleInfo {
  id: string;
  severity: "warning" | "error";
  stage: "source" | "output";
  summary: string;
  fix: string;
  /** The rule is for a whole email and is skipped for a fragment */
  whole_email: boolean;
}

/** Transform Inky HTML into email-safe table markup. */
export function transform(html: string, options?: TransformOptions): string;

/** Transform Inky HTML and inline CSS from <style> blocks. */
export function transformInline(html: string): string;

/**
 * Merge data into a template, transform it, and inline CSS.
 * `data` is an object or a JSON string of merge variables.
 * Throws when the data is not valid JSON, or when the template cannot be
 * parsed or rendered.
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

/**
 * Validate an Inky template and return diagnostics.
 * Throws when an option is not valid, such as an unknown rule id.
 */
export function validate(
  html: string,
  options?: ValidateOptions
): Diagnostic[];

/** The Inky components: what each is for, its attributes and an example. */
export function components(): ComponentInfo[];

/** The components a template uses, in the order they first appear. */
export function componentsUsed(html: string): ComponentUse[];

/** The validation rules: what each checks and how to fix it. */
export function rules(): RuleInfo[];

/** The variables of the stylesheet that the `variables` option of `build` can set. */
export function variables(): VariableInfo[];

/**
 * Run the build pipeline of `inky build` on one template: layout, includes
 * and custom components, data merge, the Inky stylesheet, the component
 * transform, CSS inlining and cleanup. The template's files come from
 * `basePath` or from `files`.
 * Throws a `BuildError` when the build fails.
 */
export function build(html: string, options?: BuildOptions): BuildResult;

/** Get the Inky version. */
export function version(): string;
