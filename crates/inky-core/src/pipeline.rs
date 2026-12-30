//! The full template-processing pipeline: layout/includes → data merge →
//! SCSS compile/inject → component transform (+ CSS inlining) → output cleanup.
//!
//! Library-safe: no printing, no process exits. Non-fatal notes are returned
//! in [`Processed::warnings`].

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::include::{self, FileIncludeResolver, IncludeResolver, NestedResolver};
use crate::{scss, Config, Inky, InkyError};

pub use crate::error::PipelineError;

pub use crate::scss::FrameworkCss;

pub struct PipelineOptions {
    pub inline_css: bool,
    /// Which part of the Inky stylesheet to use.
    pub framework_css: FrameworkCss,
    pub components_dir: String,
    /// Theme variables for the stylesheet, such as
    /// `("primary-color", "#F97318")`. See [`crate::scss::variables_scss`].
    pub variables: Vec<(String, String)>,
    /// The template is a part of an email, not a whole email: the output
    /// gets no `<html>`, `<head>` or `<body>` around it.
    pub fragment: bool,
    /// Take the `<style>` blocks out of the HTML and give their CSS in
    /// [`Processed::css`]: a host that puts a fragment in its own page
    /// places the CSS itself.
    pub separate_css: bool,
    /// Leave out the rules of the stylesheet for classes that the email
    /// does not use.
    pub trim_css: bool,
}

impl Default for PipelineOptions {
    fn default() -> Self {
        Self {
            inline_css: true,
            framework_css: FrameworkCss::Full,
            components_dir: "components".to_string(),
            variables: Vec::new(),
            fragment: false,
            separate_css: false,
            trim_css: false,
        }
    }
}

#[derive(Debug)]
pub struct Processed {
    pub html: String,
    /// The CSS of the `<style>` blocks, when the options ask for it apart
    /// from the HTML.
    pub css: Option<String>,
    pub warnings: Vec<String>,
    /// The template with its layout, includes and custom components
    /// resolved and its data merged: the whole email as Inky source. The
    /// validation rules about a whole email look at this (see
    /// [`crate::validate::validate_source_assembled`]).
    pub assembled: String,
}

pub struct Pipeline {
    inky: Inky,
    config: Config,
    options: PipelineOptions,
}

impl Pipeline {
    pub fn new(config: Config, options: PipelineOptions) -> Self {
        Self {
            inky: Inky::with_config(config.clone()),
            config,
            options,
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Run the full pipeline on one template.
    ///
    /// `base_path` is the directory used to resolve layouts, includes,
    /// custom components, linked SCSS, and linked CSS. `None` disables
    /// filesystem resolution (stdin-style input).
    pub fn process(
        &self,
        html: &str,
        base_path: Option<&Path>,
        data: Option<&serde_json::Value>,
    ) -> Result<Processed, PipelineError> {
        match base_path {
            Some(base) => {
                let files = FileIncludeResolver::new(base);
                self.process_with_files(html, Some(&files), data)
            }
            None => self.process_with_files(html, None, data),
        }
    }

    /// Run the full pipeline on one template, with every file it names read
    /// through `files`: the layout, includes, custom components, linked SCSS
    /// and linked CSS. A path is as the template writes it, relative to the
    /// template. Custom components are asked for inside the components
    /// directory (`components/card.inky`). `None` reads no files.
    ///
    /// This is how a host without a file system builds: it gives the files
    /// from memory.
    pub fn process_with_files(
        &self,
        html: &str,
        files: Option<&dyn IncludeResolver>,
        data: Option<&serde_json::Value>,
    ) -> Result<Processed, PipelineError> {
        let mut warnings = Vec::new();

        // Layout → custom components → includes
        let mut html = if let Some(files) = files {
            let with_layout = include::process_layout_with_resolver(html, files)
                .map_err(|e| fail(e, &mut warnings))?;

            let components_dir = self.options.components_dir.as_str();
            let in_components_dir = NestedResolver::new(files, components_dir);
            let components: &dyn IncludeResolver = if components_dir.is_empty() {
                files
            } else {
                &in_components_dir
            };
            let with_components =
                include::process_custom_components_with_resolver(&with_layout, components)
                    .map_err(|e| fail(e, &mut warnings))?;

            include::process_includes_with_resolver(&with_components, files)
                .map_err(|e| fail(e, &mut warnings))?
        } else {
            html.to_string()
        };

        // MiniJinja template merge (after includes, before transform)
        if let Some(data) = data {
            html = crate::templating::render_template(&html, data, false)
                .map_err(|e| fail(e, &mut warnings))?;
        }

        let assembled = html.clone();

        // A table or an image that the author wrote keeps the look of the
        // email around it: see `css::for_generated_markup`. In a `<style>`
        // block the rules give way to the CSS of the host as they are.
        let own_markup =
            self.options.framework_css == FrameworkCss::Components && self.options.inline_css;

        if self.options.framework_css != FrameworkCss::None {
            let (cleaned, sass, scss_warnings) = scss::extract_author_sass(&html, files);
            warnings.extend(scss_warnings);
            html = cleaned;

            let scss::CssParts {
                author: author_css,
                framework: css,
                notes,
            } = scss::compile_css_parts(&sass, self.options.framework_css, &self.options.variables)
                .map_err(|e| fail(e, &mut warnings))?;
            warnings.extend(notes);
            // After the compile: SCSS that does not compile is an error,
            // and a note about one of its variables would only be noise.
            warnings.extend(crate::theme_variables::unknown_variable_warnings(
                sass.source(),
            ));
            let css = if self.options.trim_css {
                // The classes are those of the output, so the components
                // are transformed once to read them.
                let used = crate::css::classes_in(&self.inky.transform(&html));
                crate::css::trim(&css, &used)
            } else {
                css
            };
            // Without the page styles, the rules for bare tags are for the
            // markup of the components only.
            let css = if own_markup {
                html = crate::css::mark_own_markup(&html);
                crate::css::for_generated_markup(&css)
            } else {
                css
            };
            let css = format!("{author_css}{css}");

            html = scss::inject_css_into_html(&html, &css);
            html = inject_color_scheme_meta(&html);
        } else {
            let (cleaned, _, scss_warnings) = scss::extract_scss_sources_with_files(&html, files);
            warnings.extend(scss_warnings);
            html = cleaned;
        }

        let result = if self.options.inline_css {
            crate::inline::inline_css_with_files(&self.inky.transform(&html), files)
                .map_err(|e| fail(e, &mut warnings))?
        } else {
            self.inky.transform(&html)
        };
        let result = if own_markup {
            crate::css::unmark_own_markup(&result)
        } else {
            result
        };

        let result = if self.options.fragment {
            unwrap_page(&result)
        } else {
            result
        };

        let result = strip_comments(&result);
        let result = break_at_rules(&result);
        let result = break_long_lines(&result);
        let result = strip_leading_whitespace(&result);
        let result = collapse_closing_tags(&result);
        let html = collapse_blank_lines(&result);

        let (html, css) = if self.options.separate_css {
            let (without, css) = crate::css::take_style_blocks(&html);
            (collapse_blank_lines(&without), Some(css))
        } else {
            (html, None)
        };

        Ok(Processed {
            html,
            css,
            warnings,
            assembled,
        })
    }
}

/// Take away the page that CSS inlining puts around a fragment: keep what
/// is inside `<body>`. A `<style>` block that the inliner left in the head
/// (media queries, dark mode) stays with the content.
fn unwrap_page(html: &str) -> String {
    let Some(body) = RE_BODY_OPEN.find(html) else {
        return html.to_string();
    };
    let head = &html[..body.start()];
    let end = html.rfind("</body>").unwrap_or(html.len());
    // A style block inside a conditional comment keeps the comment: the
    // rules are for one client only.
    let styles: String = RE_HEAD_STYLE
        .find_iter(head)
        .map(|m| m.as_str())
        .filter(|block| block.to_ascii_lowercase().contains("<style"))
        .collect();
    format!("{}{}", html[body.end()..end].trim(), styles)
}

/// Build a [`PipelineError`], moving the warnings collected so far onto it
/// so they aren't lost on the Err path.
fn fail(error: InkyError, warnings: &mut Vec<String>) -> PipelineError {
    PipelineError::new(error, std::mem::take(warnings))
}

static RE_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static RE_TABLE_TAGS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(</?(table|tbody|tr|td|th)[\s>])").unwrap());
static RE_CLOSING_TAGS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)(^</(?:table|tbody|tr|td|th)>\n){2,}").unwrap());
static RE_LEADING_WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s+<").unwrap());
static RE_BODY_OPEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<body(?:\s[^>]*)?>").unwrap());
static RE_HEAD_STYLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?si)<!--\[if[^\]]*\]>.*?<!\[endif\]-->|<style[^>]*>.*?</style>").unwrap()
});
static RE_HEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<head(?:\s[^>]*)?>").unwrap());
static RE_COLOR_SCHEME_META: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<meta\s[^>]*name\s*=\s*["']?(?:supported-)?color-schemes?["'\s/>]"#).unwrap()
});
static RE_PRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?si)<pre[^>]*>.*?</pre>").unwrap());
static RE_BLANK_LINES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n\s*\n(\s*\n)*").unwrap());
static RE_STYLE_CONTENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)(<style>)(.*?)(</style>)").unwrap());

/// Break long lines inside <style> blocks by inserting newlines
/// before @media rules and between CSS rule groups.
fn break_at_rules(html: &str) -> String {
    RE_STYLE_CONTENT
        .replace_all(html, |caps: &regex::Captures| {
            let css = &caps[2];
            let css = css.replace(" @media", "\n@media");
            // Break between CSS rules (}selector{) but keep }} together
            let css = css.replace("}", "}\n");
            let css = css.replace("}\n}", "}}");
            format!("{}{}{}", &caps[1], css.trim(), &caps[3])
        })
        .to_string()
}

/// Strip HTML comments, preserving MSO conditional comments.
fn strip_comments(html: &str) -> String {
    RE_COMMENT
        .replace_all(html, |caps: &regex::Captures| {
            let comment = &caps[0];
            if comment.starts_with("<!--[if ") || comment.contains("<![endif]") {
                comment.to_string()
            } else {
                String::new()
            }
        })
        .to_string()
}

/// Insert newlines before and after table structure tags to prevent lines
/// exceeding RFC 2822's 998-character limit. Whitespace between table
/// elements (<table>, <tbody>, <tr>, <td>, <th>) is ignored by email clients,
/// so this is safe and does not affect rendering.
fn break_long_lines(html: &str) -> String {
    RE_TABLE_TAGS
        .replace_all(html, |caps: &regex::Captures| {
            let tag = &caps[0];
            if tag.starts_with("</") {
                // Closing tag: newline before it
                format!("\n{}", tag)
            } else {
                // Opening tag: newline before it
                format!("\n{}", tag)
            }
        })
        .to_string()
}

/// Collapse consecutive lines that contain only closing table tags into a single line.
/// e.g., `</th>\n</tr>\n</tbody>\n</table>\n` becomes `</th></tr></tbody></table>\n`
fn collapse_closing_tags(html: &str) -> String {
    RE_CLOSING_TAGS
        .replace_all(html, |caps: &regex::Captures| {
            let s = &caps[0];
            // Join all closing tags, keep one trailing newline
            let joined: String = s.lines().collect::<Vec<_>>().join("");
            format!("{}\n", joined)
        })
        .to_string()
}

/// Strip leading whitespace from lines that start with an HTML tag.
fn strip_leading_whitespace(html: &str) -> String {
    RE_LEADING_WS.replace_all(html, "<").to_string()
}

/// Inject `<meta name="color-scheme">` and `<meta name="supported-color-schemes">`
/// into `<head>` if dark mode styles are present and the meta tags aren't already there.
fn inject_color_scheme_meta(html: &str) -> String {
    // Only inject if dark mode styles exist in the output
    if !html.contains("prefers-color-scheme") {
        return html.to_string();
    }

    // Don't inject if the author already has one. The CSS itself always
    // holds the words `color-scheme` (in `prefers-color-scheme`), so look
    // for the meta tag, not for the words.
    if RE_COLOR_SCHEME_META.is_match(html) {
        return html.to_string();
    }

    let meta_tags = r#"<meta name="color-scheme" content="light dark">
<meta name="supported-color-schemes" content="light dark">"#;

    // Insert after opening <head> tag
    if let Some(m) = RE_HEAD.find(html) {
        let mut result = String::with_capacity(html.len() + meta_tags.len() + 2);
        result.push_str(&html[..m.end()]);
        result.push('\n');
        result.push_str(meta_tags);
        result.push_str(&html[m.end()..]);
        return result;
    }

    html.to_string()
}

/// Remove consecutive blank lines, preserving content inside <pre> blocks.
fn collapse_blank_lines(html: &str) -> String {
    let mut result = String::with_capacity(html.len());
    let mut last_end = 0;

    for m in RE_PRE.find_iter(html) {
        result.push_str(&do_collapse(&html[last_end..m.start()]));
        result.push_str(m.as_str());
        last_end = m.end();
    }

    result.push_str(&do_collapse(&html[last_end..]));
    result
}

fn do_collapse(s: &str) -> String {
    RE_BLANK_LINES.replace_all(s, "\n").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    fn pipe() -> Pipeline {
        Pipeline::new(Config::default(), PipelineOptions::default())
    }

    /// Files held in memory, as a host without a file system gives them.
    struct Files(std::collections::HashMap<&'static str, &'static str>);

    impl crate::include::IncludeResolver for Files {
        fn resolve(&self, path: &str) -> Result<String, InkyError> {
            self.0
                .get(path)
                .map(|content| content.to_string())
                .ok_or_else(|| InkyError::Include(format!("No file named {path}")))
        }
    }

    fn memory_files() -> Files {
        Files(std::collections::HashMap::from([
            (
                "shell.inky",
                r#"<html><head><link rel="stylesheet" href="theme.scss"><link rel="stylesheet" href="extra.css"></head><body><yield></body></html>"#,
            ),
            ("partials/header.inky", "<h1>$title$</h1>"),
            ("components/note.inky", r#"<p class="note"><yield></p>"#),
            ("theme.scss", "$primary-color: #aa0000;\n"),
            ("extra.css", ".note { letter-spacing: 3px; }"),
        ]))
    }

    const MEMORY_TEMPLATE: &str = r##"<layout src="shell.inky">
<container>
<include src="partials/header.inky" title="News">
<ink-note>Read this</ink-note>
<button href="https://x.dev">Go</button>
</container>"##;

    #[test]
    fn a_build_reads_every_file_through_the_resolver() {
        let files = memory_files();
        let out = pipe()
            .process_with_files(MEMORY_TEMPLATE, Some(&files), None)
            .unwrap();

        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
        assert!(out.html.contains("<h1"), "include: {}", out.html);
        assert!(out.html.contains("News"), "include variable");
        assert!(out.html.contains("Read this"), "custom component");
        assert!(out.html.contains("letter-spacing:3px"), "linked CSS");
        assert!(out.html.contains("background:#a00"), "linked SCSS");
        assert!(!out.html.contains("theme.scss"), "the SCSS link is removed");
    }

    #[test]
    fn a_linked_scss_file_the_resolver_does_not_have_is_a_warning() {
        let mut files = memory_files();
        files.0.remove("theme.scss");
        let out = pipe()
            .process_with_files(MEMORY_TEMPLATE, Some(&files), None)
            .unwrap();
        assert_eq!(
            out.warnings,
            vec!["Failed to read SCSS file 'theme.scss': No file named theme.scss".to_string()]
        );
    }

    #[test]
    fn a_components_directory_with_no_name_is_the_template_directory() {
        let files = Files(std::collections::HashMap::from([(
            "note.inky",
            "<p>A note</p>",
        )]));
        let options = PipelineOptions {
            components_dir: String::new(),
            ..PipelineOptions::default()
        };
        let out = Pipeline::new(Config::default(), options)
            .process_with_files("<ink-note />", Some(&files), None)
            .unwrap();
        assert!(out.html.contains("A note"), "{}", out.html);
    }

    #[test]
    fn transforms_components_through_pipeline() {
        let out = pipe()
            .process(r#"<button href="https://x.dev">Go</button>"#, None, None)
            .unwrap();
        assert!(out.html.contains(r#"class="button""#));
        assert!(out.warnings.is_empty());
    }

    #[test]
    fn framework_css_injected_into_head() {
        let input =
            "<html><head><title>T</title></head><body><row><column>x</column></row></body></html>";
        let out = pipe().process(input, None, None).unwrap();
        // Framework CSS is inlined into elements AND the media-query residue
        // stays in a <style> block in head.
        assert!(out.html.contains("<style"));
        assert!(out.html.contains("@media"));
    }

    #[test]
    fn dark_mode_styles_add_the_color_scheme_meta_tags() {
        let input =
            "<html><head><title>T</title></head><body><container>x</container></body></html>";
        let out = pipe().process(input, None, None).unwrap();
        assert!(
            out.html.contains("prefers-color-scheme"),
            "the framework styles have no dark mode rules"
        );
        assert!(
            out.html
                .contains(r#"<meta name="color-scheme" content="light dark">"#),
            "no color-scheme meta tag: {}",
            out.html
        );
        assert!(out
            .html
            .contains(r#"<meta name="supported-color-schemes" content="light dark">"#));
    }

    #[test]
    fn an_author_color_scheme_meta_tag_is_the_only_one() {
        let input = r#"<html><head><meta name="color-scheme" content="light"></head><body><container>x</container></body></html>"#;
        let out = pipe().process(input, None, None).unwrap();
        assert_eq!(out.html.matches(r#"name="color-scheme""#).count(), 1);
        assert!(out
            .html
            .contains(r#"<meta name="color-scheme" content="light">"#));
        assert!(!out.html.contains("supported-color-schemes"));
    }

    #[test]
    fn a_header_element_is_not_taken_for_the_head() {
        let out = pipe()
            .process("<header><p>Top</p></header>", None, None)
            .unwrap();
        assert!(
            !out.html.contains(r#"name="color-scheme""#),
            "meta tags written into <header>: {}",
            out.html
        );
    }

    #[test]
    fn no_framework_css_option_skips_injection() {
        let p = Pipeline::new(
            Config::default(),
            PipelineOptions {
                framework_css: FrameworkCss::None,
                inline_css: false,
                ..Default::default()
            },
        );
        let out = p.process("<p>hi</p>", None, None).unwrap();
        assert!(!out.html.contains("<style"));
    }

    #[test]
    fn scss_style_blocks_are_extracted_not_leaked() {
        let p = Pipeline::new(
            Config::default(),
            PipelineOptions {
                framework_css: FrameworkCss::None,
                inline_css: false,
                ..Default::default()
            },
        );
        let input = r#"<style type="text/scss">$x: 1;</style><p>hi</p>"#;
        let out = p.process(input, None, None).unwrap();
        assert!(!out.html.contains("text/scss"));
        assert!(out.html.contains("<p>hi</p>"));
    }

    #[test]
    fn merge_data_applied() {
        let data = serde_json::json!({"name": "Joe"});
        let p = Pipeline::new(
            Config::default(),
            PipelineOptions {
                framework_css: FrameworkCss::None,
                inline_css: false,
                ..Default::default()
            },
        );
        let out = p
            .process("<p>Hello {{ name }}</p>", None, Some(&data))
            .unwrap();
        assert!(out.html.contains("Hello Joe"));
    }

    #[test]
    fn missing_layout_is_an_error_not_empty_output() {
        let dir = std::env::temp_dir().join("inky-pipeline-missing-layout");
        std::fs::create_dir_all(&dir).unwrap();
        let res = pipe().process(
            r#"<layout src="nope.html"><p>x</p></layout>"#,
            Some(&dir),
            None,
        );
        assert!(
            res.is_err(),
            "missing layout must be Err, got {:?}",
            res.map(|p| p.html)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn comments_stripped_but_mso_preserved() {
        let p = Pipeline::new(
            Config::default(),
            PipelineOptions {
                framework_css: FrameworkCss::None,
                inline_css: false,
                ..Default::default()
            },
        );
        let input = "<!-- note --><!--[if mso]><table></table><![endif]--><p>x</p>";
        let out = p.process(input, None, None).unwrap();
        assert!(!out.html.contains("note"));
        assert!(out.html.contains("<!--[if mso]>"));
    }

    #[test]
    fn pipeline_error_carries_prior_warnings() {
        // A warning-producing linked SCSS (missing file) followed by a fatal
        // SCSS compile error: the warning must survive on the Err path.
        let dir = std::env::temp_dir().join("inky-e5-warn-then-fail");
        std::fs::create_dir_all(&dir).unwrap();
        let input = r#"<html><head>
<link rel="stylesheet" href="nope.scss">
<style type="text/scss">$broken: {</style>
</head><body><p>x</p></body></html>"#;
        let err = pipe().process(input, Some(&dir), None).unwrap_err();
        assert!(
            matches!(err.error, crate::InkyError::Scss(_)),
            "wrong variant: {}",
            err
        );
        assert_eq!(
            err.warnings.len(),
            1,
            "warning lost on Err path: {:?}",
            err.warnings
        );
        assert!(err.warnings[0].contains("nope.scss"));
        assert!(
            err.to_string().starts_with("SCSS compilation failed:"),
            "prefix changed: {}",
            err
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn pipeline_template_error_prefix_preserved() {
        let p = Pipeline::new(
            Config::default(),
            PipelineOptions {
                framework_css: FrameworkCss::None,
                inline_css: false,
                ..Default::default()
            },
        );
        let data = serde_json::json!({});
        let err = p.process("{% invalid", None, Some(&data)).unwrap_err();
        assert!(
            err.to_string()
                .starts_with("Template merge failed: Template parse error:"),
            "prefix chain changed: {}",
            err
        );
        assert!(err.warnings.is_empty());
    }

    #[test]
    fn pipeline_include_error_unprefixed() {
        let dir = std::env::temp_dir().join("inky-e5-layout-err");
        std::fs::create_dir_all(&dir).unwrap();
        let err = pipe()
            .process(
                r#"<layout src="nope.html"><p>x</p></layout>"#,
                Some(&dir),
                None,
            )
            .unwrap_err();
        assert!(
            err.to_string().starts_with("Failed to load layout"),
            "prefix added: {}",
            err
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn unreadable_linked_scss_is_warning_not_error() {
        let dir = std::env::temp_dir().join("inky-pipeline-scss-warn");
        std::fs::create_dir_all(&dir).unwrap();
        let input = r#"<html><head><link rel="stylesheet" href="nope.scss"></head><body><p>x</p></body></html>"#;
        let out = pipe().process(input, Some(&dir), None).unwrap();
        assert_eq!(out.warnings.len(), 1);
        assert!(out.warnings[0].contains("nope.scss"));
        std::fs::remove_dir_all(&dir).ok();
    }

    // --- post-pass functions, moved verbatim from inky-cli's build.rs ---

    #[test]
    fn strip_comments_removes_regular_comments() {
        let html = "<p>a</p><!-- note --><p>b</p>";
        assert_eq!(strip_comments(html), "<p>a</p><p>b</p>");
    }

    #[test]
    fn strip_comments_preserves_mso_conditionals() {
        let html = "<!--[if mso]><table></table><![endif]-->";
        assert_eq!(strip_comments(html), html);
    }

    #[test]
    fn strip_comments_preserves_downlevel_revealed_pair() {
        // Emitted by inky-core's <not-outlook> and bulletproof buttons.
        let html = r##"<!--[if !mso]><!--><a href="#">btn</a><!--<![endif]-->"##;
        assert_eq!(strip_comments(html), html);
    }
}
