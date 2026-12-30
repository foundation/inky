//! Framework SCSS compilation: embeds the Inky SCSS tree, extracts user
//! SCSS from templates, compiles via grass, and injects the CSS.

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::include::{load_failure, FileIncludeResolver, IncludeResolver};
use crate::InkyError;

// Embed all SCSS files into the binary
const SCSS_FILES: &[(&str, &str)] = &[
    ("inky.scss", include_str!("../scss/inky.scss")),
    (
        "inky-components.scss",
        include_str!("../scss/inky-components.scss"),
    ),
    (
        "settings/_index.scss",
        include_str!("../scss/settings/_index.scss"),
    ),
    (
        "settings/_settings.scss",
        include_str!("../scss/settings/_settings.scss"),
    ),
    ("util/_index.scss", include_str!("../scss/util/_index.scss")),
    ("util/_util.scss", include_str!("../scss/util/_util.scss")),
    ("_global.scss", include_str!("../scss/_global.scss")),
    (
        "components/_normalize.scss",
        include_str!("../scss/components/_normalize.scss"),
    ),
    (
        "components/_alignment.scss",
        include_str!("../scss/components/_alignment.scss"),
    ),
    (
        "components/_visibility.scss",
        include_str!("../scss/components/_visibility.scss"),
    ),
    (
        "components/_typography.scss",
        include_str!("../scss/components/_typography.scss"),
    ),
    (
        "components/_button.scss",
        include_str!("../scss/components/_button.scss"),
    ),
    (
        "components/_callout.scss",
        include_str!("../scss/components/_callout.scss"),
    ),
    (
        "components/_thumbnail.scss",
        include_str!("../scss/components/_thumbnail.scss"),
    ),
    (
        "components/_menu.scss",
        include_str!("../scss/components/_menu.scss"),
    ),
    (
        "components/_outlook-first.scss",
        include_str!("../scss/components/_outlook-first.scss"),
    ),
    (
        "components/_media-query.scss",
        include_str!("../scss/components/_media-query.scss"),
    ),
    (
        "components/_divider.scss",
        include_str!("../scss/components/_divider.scss"),
    ),
    (
        "components/_blockquote.scss",
        include_str!("../scss/components/_blockquote.scss"),
    ),
    (
        "components/_alert.scss",
        include_str!("../scss/components/_alert.scss"),
    ),
    (
        "components/_card.scss",
        include_str!("../scss/components/_card.scss"),
    ),
    (
        "components/_badge.scss",
        include_str!("../scss/components/_badge.scss"),
    ),
    (
        "components/_code-box.scss",
        include_str!("../scss/components/_code-box.scss"),
    ),
    (
        "components/_dark-mode.scss",
        include_str!("../scss/components/_dark-mode.scss"),
    ),
    ("grid/_grid.scss", include_str!("../scss/grid/_grid.scss")),
    (
        "grid/_block-grid.scss",
        include_str!("../scss/grid/_block-grid.scss"),
    ),
];

const EMBEDDED_ROOT: &str = "/embedded/scss";
const ENTRY_FILENAME: &str = "__entry.scss";

/// Virtual filesystem serving embedded SCSS files to grass.
#[derive(Debug)]
struct EmbeddedFs {
    files: HashMap<PathBuf, Vec<u8>>,
    dirs: HashSet<PathBuf>,
}

impl EmbeddedFs {
    /// Build the embedded FS with a synthetic entry file that prepends
    /// the user's SCSS and then imports the framework.
    fn with_entry(user_scss: &str, stylesheet: &str) -> Self {
        let mut files = HashMap::new();
        let mut dirs = HashSet::new();

        let root = PathBuf::from(EMBEDDED_ROOT);
        dirs.insert(root.clone());

        for (rel_path, content) in SCSS_FILES {
            let full_path = root.join(rel_path);

            let mut parent = full_path.parent();
            while let Some(p) = parent {
                if !dirs.insert(p.to_path_buf()) {
                    break;
                }
                parent = p.parent();
            }

            files.insert(full_path, content.as_bytes().to_vec());
        }

        let entry_contents = format!("{}\n@import '{}';\n", user_scss, stylesheet);
        files.insert(root.join(ENTRY_FILENAME), entry_contents.into_bytes());

        EmbeddedFs { files, dirs }
    }
}

/// Normalize a path by resolving `..` and `.` components.
fn normalize_path(path: &Path) -> PathBuf {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::CurDir => {}
            other => components.push(other),
        }
    }
    components.iter().collect()
}

impl grass::Fs for EmbeddedFs {
    fn is_dir(&self, path: &Path) -> bool {
        self.dirs.contains(&normalize_path(path))
    }

    fn is_file(&self, path: &Path) -> bool {
        self.files.contains_key(&normalize_path(path))
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let normalized = normalize_path(path);
        self.files.get(&normalized).cloned().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, format!("{}", normalized.display()))
        })
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        Ok(normalize_path(path))
    }
}

/// Extract raw SCSS text from `<style type="text/scss">` blocks and
/// `<link rel="stylesheet" href="*.scss">` tags, and strip those nodes from the HTML.
///
/// Linked files are concatenated first, then inline `<style>` blocks — so inline
/// SCSS can override linked theme values.
///
/// Returns (html_with_scss_elements_removed, concatenated_user_scss, warnings).
pub fn extract_scss_sources(html: &str, base_path: Option<&Path>) -> (String, String, Vec<String>) {
    match base_path {
        Some(base) => extract_scss_sources_with_files(html, Some(&FileIncludeResolver::new(base))),
        None => extract_scss_sources_with_files(html, None),
    }
}

/// [`extract_scss_sources`] with the linked files read through a resolver.
pub fn extract_scss_sources_with_files(
    html: &str,
    files: Option<&dyn IncludeResolver>,
) -> (String, String, Vec<String>) {
    let mut warnings: Vec<String> = Vec::new();

    let html_comment_re = Regex::new(r"(?s)<!--.*?-->").unwrap();
    let style_re =
        Regex::new(r#"(?si)<style\s+type\s*=\s*["']text/scss["']\s*>(.*?)</style>"#).unwrap();
    let link_re =
        Regex::new(r#"<link\s+[^>]*href\s*=\s*["']([^"']+\.scss)["'][^>]*/?\s*>"#).unwrap();

    // Strip HTML comments so we don't extract from commented-out examples.
    let html_no_comments = html_comment_re.replace_all(html, "");

    let mut linked = String::new();
    if let Some(files) = files {
        for cap in link_re.captures_iter(&html_no_comments) {
            let href = &cap[1];
            match files.resolve(href) {
                Ok(content) => {
                    linked.push_str(&content);
                    if !content.ends_with('\n') {
                        linked.push('\n');
                    }
                }
                Err(e) => warnings.push(load_failure("read SCSS file", href, e)),
            }
        }
    }

    let mut inline = String::new();
    for cap in style_re.captures_iter(&html_no_comments) {
        inline.push_str(&cap[1]);
        if !cap[1].ends_with('\n') {
            inline.push('\n');
        }
    }

    let mut combined = linked;
    combined.push_str(&inline);

    let cleaned = style_re.replace_all(html, "").to_string();
    let cleaned = link_re.replace_all(&cleaned, "").to_string();
    (cleaned, combined, warnings)
}

/// Which part of the Inky stylesheet a build uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrameworkCss {
    /// The whole framework: resets, typography, grid and components.
    #[default]
    Full,
    /// The grid and the components only. No typography and no rule for the
    /// page or for plain text elements, so content that is placed in another
    /// email keeps that email's fonts and colors.
    Components,
    /// No framework styles.
    None,
}

impl From<bool> for FrameworkCss {
    fn from(on: bool) -> Self {
        if on {
            Self::Full
        } else {
            Self::None
        }
    }
}

impl std::str::FromStr for FrameworkCss {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "full" => Ok(Self::Full),
            "components" => Ok(Self::Components),
            "none" => Ok(Self::None),
            other => Err(format!(
                "unknown framework CSS mode '{other}' (use full, components or none)"
            )),
        }
    }
}

/// Compile the embedded Inky framework SCSS together with user SCSS.
///
/// The user SCSS is prepended before `@import 'inky';`, so user variable
/// definitions (without `!default`) override the framework's `!default` values.
/// Arbitrary SCSS — maps, `@each` loops, custom selectors — is supported.
pub fn compile_framework_scss(user_scss: &str) -> Result<String, InkyError> {
    compile_css(user_scss, FrameworkCss::Full, &[])
}

/// Compile the Inky stylesheet for a build.
///
/// `variables` are theme settings such as `("primary-color", "#F97318")`.
/// They are written before the user SCSS, so a `<style type="text/scss">`
/// block in the template still wins. Each value must be one plain SCSS value
/// (see [`variables_scss`]). [`FrameworkCss::None`] compiles to no CSS.
pub fn compile_css(
    user_scss: &str,
    mode: FrameworkCss,
    variables: &[(String, String)],
) -> Result<String, InkyError> {
    let stylesheet = match mode {
        FrameworkCss::Full => "inky",
        FrameworkCss::Components => "inky-components",
        FrameworkCss::None => return Ok(String::new()),
    };
    check_variable_names(variables, user_scss)?;
    let source = format!("{}{}", variables_scss(variables)?, user_scss);
    let embedded_fs = EmbeddedFs::with_entry(&source, stylesheet);
    let entry_path = format!("{}/{}", EMBEDDED_ROOT, ENTRY_FILENAME);
    let options = grass::Options::default()
        .style(grass::OutputStyle::Compressed)
        .fs(&embedded_fs);

    let css =
        grass::from_path(&entry_path, &options).map_err(|e| InkyError::Scss(e.to_string()))?;
    Ok(css.replace(" !important", "!important"))
}

/// A rule that marks where the SCSS of the author ends and the framework
/// begins. The author's SCSS is written first, so that it can set the
/// variables of the framework.
const BOUNDARY_SCSS: &str = "inky-framework-begins { top: 0; }";
const BOUNDARY_CSS: &str = "inky-framework-begins{top:0}";

/// Like [`compile_css`], in two parts: the CSS of the author's own SCSS,
/// and the CSS of the framework.
pub(crate) fn compile_css_parts(
    user_scss: &str,
    mode: FrameworkCss,
    variables: &[(String, String)],
) -> Result<(String, String), InkyError> {
    let css = compile_css(&format!("{user_scss}\n{BOUNDARY_SCSS}"), mode, variables)?;
    Ok(match css.split_once(BOUNDARY_CSS) {
        Some((author, framework)) => (author.to_string(), framework.to_string()),
        None => (String::new(), css),
    })
}

/// Turn theme variables into SCSS assignments (`$name: value;`).
///
/// The values become SCSS source, and they may come from a settings screen
/// or a database, so each one must be a single plain value: a name of
/// lowercase letters, digits and hyphens, and a value made of letters,
/// digits, spaces and `# , . % ' " ( ) - _` only. The only functions a
/// value may call are the color functions `rgb`, `rgba`, `hsl` and `hsla`.
pub fn variables_scss(variables: &[(String, String)]) -> Result<String, InkyError> {
    let mut scss = String::new();
    for (name, value) in variables {
        let name_ok = name
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !name_ok {
            return Err(InkyError::Scss(format!(
                "Variable name '{name}' is not valid: use lowercase letters, digits and hyphens, without the $"
            )));
        }
        let value = value.trim();
        if let Some(problem) = value_problem(value) {
            return Err(InkyError::Scss(format!(
                "Value of variable '{name}' {problem}. A variable takes one plain value such as a color, a size or a font list"
            )));
        }
        scss.push_str(&format!("${name}: {value};\n"));
    }
    Ok(scss)
}

/// Functions a variable value may call.
const VALUE_FUNCTIONS: &[&str] = &["rgb", "rgba", "hsl", "hsla"];

/// Why a variable value is refused, or `None` when it is one plain value.
fn value_problem(value: &str) -> Option<String> {
    static RE_CALL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([A-Za-z_][A-Za-z0-9_-]*)\s*\(").unwrap());
    if value.is_empty() {
        return Some("is empty".to_string());
    }
    if value.chars().count() > 200 {
        return Some("is longer than 200 characters".to_string());
    }
    let allowed = |c: char| c.is_alphanumeric() || " #,.%'\"()-_".contains(c);
    if let Some(bad) = value.chars().find(|c| !allowed(*c)) {
        let shown = if bad.is_control() {
            "a line break or control character".to_string()
        } else {
            format!("'{bad}'")
        };
        return Some(format!(
            "has {shown}, which is not allowed (letters, digits, spaces and # , . % ' \" ( ) - _ are)"
        ));
    }
    for call in RE_CALL.captures_iter(value) {
        let function = &call[1];
        if !VALUE_FUNCTIONS.contains(&function) {
            return Some(format!(
                "calls {function}(), which is not allowed (rgb, rgba, hsl and hsla are)"
            ));
        }
    }
    None
}

/// One variable of the framework stylesheet.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct VariableInfo {
    /// The name, without the `$`.
    pub name: String,
    /// The default as the stylesheet writes it: a value, or an expression
    /// that may name other variables (`$light-gray`).
    pub default: String,
    /// The part of the stylesheet the variable belongs to: `Global`,
    /// `Button`, `Dark mode`.
    pub group: String,
    /// What the variable is for, when the stylesheet says so.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub description: Option<String>,
}

/// The variables a build can set: every `$name: value !default` at the top
/// level of the framework stylesheet, in the order of the stylesheet.
pub fn variables() -> &'static [VariableInfo] {
    static VARIABLES: LazyLock<Vec<VariableInfo>> = LazyLock::new(|| {
        let mut seen = HashSet::new();
        SCSS_FILES
            .iter()
            .flat_map(|(path, source)| variables_of(path, source))
            .filter(|variable| seen.insert(variable.name.clone()))
            .collect()
    });
    &VARIABLES
}

/// The names of [`variables`], sorted.
pub fn variable_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = variables().iter().map(|v| v.name.as_str()).collect();
    names.sort_unstable();
    names
}

/// The `!default` variables of one stylesheet file.
fn variables_of(path: &str, source: &str) -> Vec<VariableInfo> {
    static RE_ASSIGNMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\$([a-z][a-z0-9-]*)\s*:").unwrap());
    static RE_HEADING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^//\s*\d+\.\s+(.+)$").unwrap());
    static RE_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

    // A file without numbered headings is one group, named after the file.
    let stem = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .trim_start_matches('_')
        .replace('-', " ");
    let mut group = stem
        .chars()
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + &stem[first.len_utf8()..])
        .unwrap_or_default();

    let mut found = Vec::new();
    // The comment lines directly above the line being read.
    let mut comment: Vec<&str> = Vec::new();
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let text = line.trim_end();
        if let Some(heading) = RE_HEADING.captures(text) {
            group = heading[1].trim().to_string();
            comment.clear();
        } else if let Some(note) = text.strip_prefix("//") {
            // A rule of dashes under a heading, and SassDoc lines, say
            // nothing about a variable.
            let note = note.trim();
            if note.starts_with('/') || note.chars().all(|c| c == '-') {
                comment.clear();
            } else {
                comment.push(note);
            }
        } else if let Some(assignment) = RE_ASSIGNMENT.captures(text) {
            let rest = &source[start + assignment.get(0).unwrap().end()..];
            let value = &rest[..value_end(rest)];
            if let Some(default) = value.trim().strip_suffix("!default") {
                found.push(VariableInfo {
                    name: assignment[1].to_string(),
                    default: RE_SPACE.replace_all(default.trim(), " ").into_owned(),
                    group: group.clone(),
                    description: (!comment.is_empty()).then(|| comment.join(" ")),
                });
            }
            comment.clear();
        } else {
            comment.clear();
        }
    }
    found
}

/// Where the value of an assignment ends: at its `;`, which is not one
/// inside brackets.
fn value_end(rest: &str) -> usize {
    let mut depth = 0usize;
    for (at, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => return at,
            _ => {}
        }
    }
    rest.len()
}

/// Refuse a variable the stylesheet does not have: a misspelled name would
/// otherwise change nothing, without a word. A name the template's own SCSS
/// assigns is accepted too.
fn check_variable_names(variables: &[(String, String)], user_scss: &str) -> Result<(), InkyError> {
    for (name, _) in variables {
        if user_scss.contains(&format!("${name}:")) {
            continue;
        }
        variable(name).map_err(InkyError::Scss)?;
    }
    Ok(())
}

/// The variable of that name. When the stylesheet has none, the reason
/// names the nearest one.
pub fn variable(name: &str) -> Result<&'static VariableInfo, String> {
    if let Some(found) = variables().iter().find(|variable| variable.name == name) {
        return Ok(found);
    }
    let nearest = crate::suggest::nearest(name, &variable_names(), 3)
        .map(|candidate| format!(" Did you mean '{candidate}'?"))
        .unwrap_or_default();
    Err(format!(
        "The stylesheet has no variable '{name}'.{nearest} For the list, run `inky variables` or call variables()"
    ))
}

/// Inject compiled CSS into HTML as a `<style>` block.
/// Places it in `<head>` if present, otherwise before the first tag.
pub fn inject_css_into_html(html: &str, css: &str) -> String {
    let style_block = format!("<style type=\"text/css\">\n{}</style>", css);

    // Try to insert before </head>. Case-insensitive regex rather than
    // to_lowercase(): lowercasing can change byte lengths (e.g. 'İ'),
    // which would misplace the offset or split a char boundary.
    let head_re = Regex::new(r"(?i)</head>").unwrap();
    if let Some(pos) = head_re.find(html).map(|m| m.start()) {
        let mut result = String::with_capacity(html.len() + style_block.len());
        result.push_str(&html[..pos]);
        result.push_str(&style_block);
        result.push('\n');
        result.push_str(&html[pos..]);
        return result;
    }

    // Try to insert after <body> or <body ...>
    let body_re = Regex::new(r"(?i)<body[^>]*>").unwrap();
    if let Some(m) = body_re.find(html) {
        let mut result = String::with_capacity(html.len() + style_block.len());
        result.push_str(&html[..m.end()]);
        result.push('\n');
        result.push_str(&style_block);
        result.push_str(&html[m.end()..]);
        return result;
    }

    // Fallback: prepend
    format!("{}\n{}", style_block, html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_framework_no_overrides() {
        let css = compile_framework_scss("").unwrap();
        assert!(
            css.len() > 1000,
            "CSS output too small: {} bytes",
            css.len()
        );
        assert!(css.contains("table.button"), "Should contain button styles");
        assert!(
            css.contains(".block-grid"),
            "Should contain block-grid styles"
        );
    }

    #[test]
    fn test_compile_framework_with_overrides() {
        let css = compile_framework_scss("$primary-color: #ff0000;").unwrap();
        assert!(
            css.contains("#ff0000") || css.contains("red"),
            "Should use overridden primary color"
        );
        // Default primary is #1a73b5 — make sure it's NOT in the output
        assert!(
            !css.contains("#1a73b5"),
            "Should not contain default primary color"
        );
    }

    #[test]
    fn test_compile_user_map_and_each() {
        // Regression: user SCSS with a map + @each loop that references
        // other user variables must compile and emit the generated rules.
        let user = r#"
$white: #FFFFFF;
$magenta: #FF00FF;
$wow: (
    "white": $white,
    "magenta": $magenta,
);
@each $name, $c in $wow {
  .bg-#{$name} { background-color: $c; }
}
"#;
        let css = compile_framework_scss(user).unwrap();
        assert!(
            css.contains(".bg-white") && css.contains("#fff"),
            "Expected .bg-white with white background in CSS"
        );
        assert!(
            css.contains(".bg-magenta") && css.contains("#f0f"),
            "Expected .bg-magenta with magenta background in CSS"
        );
    }

    #[test]
    fn test_extract_scss_sources() {
        let html = r#"<html>
<head>
<style type="text/scss">
$primary-color: #ff0000;
$global-width: 640px;
</style>
</head>
<body><p>Hello</p></body>
</html>"#;

        let (cleaned, scss, _warnings) = extract_scss_sources(html, None);
        assert!(scss.contains("$primary-color: #ff0000;"));
        assert!(scss.contains("$global-width: 640px;"));
        assert!(!cleaned.contains("text/scss"));
        assert!(cleaned.contains("<p>Hello</p>"));
    }

    #[test]
    fn test_extract_no_scss_blocks() {
        let html = "<html><body><p>No scss here</p></body></html>";
        let (cleaned, scss, _warnings) = extract_scss_sources(html, None);
        assert!(scss.is_empty());
        assert_eq!(cleaned, html);
    }

    #[test]
    fn test_extract_scss_from_linked_file() {
        let dir = std::env::temp_dir().join("inky-test-scss");
        std::fs::create_dir_all(&dir).unwrap();
        let scss_file = dir.join("theme.scss");
        std::fs::write(
            &scss_file,
            "$primary-color: #cc0000;\n$global-width: 700px;\n",
        )
        .unwrap();

        let html =
            r#"<html><head><link rel="stylesheet" href="theme.scss"></head><body></body></html>"#;
        let (cleaned, scss, _warnings) = extract_scss_sources(html, Some(&dir));

        assert!(scss.contains("$primary-color: #cc0000;"));
        assert!(scss.contains("$global-width: 700px;"));
        assert!(!cleaned.contains("theme.scss"));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_extract_linked_then_inline_order() {
        // Linked files should come before inline <style> blocks in the
        // concatenated source, so inline blocks can override linked values.
        let dir = std::env::temp_dir().join("inky-test-order");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("theme.scss"), "$primary-color: #aa0000;\n").unwrap();

        let html = r#"<html><head>
<link rel="stylesheet" href="theme.scss">
<style type="text/scss">$primary-color: #00aa00;</style>
</head><body></body></html>"#;
        let (_, scss, _warnings) = extract_scss_sources(html, Some(&dir));

        let linked_pos = scss.find("#aa0000").expect("linked value missing");
        let inline_pos = scss.find("#00aa00").expect("inline value missing");
        assert!(linked_pos < inline_pos, "linked should precede inline");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_extract_missing_linked_file_warns() {
        let dir = std::env::temp_dir().join("inky-test-scss-missing");
        std::fs::create_dir_all(&dir).unwrap();
        let html =
            r#"<html><head><link rel="stylesheet" href="nope.scss"></head><body></body></html>"#;
        let (_, scss, warnings) = extract_scss_sources(html, Some(&dir));
        assert!(scss.is_empty());
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("nope.scss"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_inject_css_into_head() {
        let html = "<html><head><title>Test</title></head><body></body></html>";
        let result = inject_css_into_html(html, "body { color: red; }");
        assert!(result.contains("<style type=\"text/css\">\nbody { color: red; }</style>\n</head>"));
    }

    #[test]
    fn test_inject_css_no_head() {
        let html = "<html><body><p>Hello</p></body></html>";
        let result = inject_css_into_html(html, "p { color: blue; }");
        assert!(result.contains("<style type=\"text/css\">"));
        assert!(result.contains("p { color: blue; }"));
    }

    #[test]
    fn inject_css_multibyte_head_offset() {
        // 'İ' lowercases to 2 chars / 3 bytes; byte offsets from a
        // lowercased copy would land mid-char in the original.
        let html = "<html><head><title>İstanbul İİİ</title></head><body></body></html>";
        let out = inject_css_into_html(html, "body{color:#000}\n");
        let style_pos = out.find("<style").unwrap();
        let head_close = out.find("</head>").unwrap();
        assert!(style_pos < head_close);
        assert!(out.contains("İstanbul"));
    }
}
