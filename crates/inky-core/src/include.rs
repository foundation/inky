use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::InkyError;

/// Trait for resolving include paths to their content.
pub trait IncludeResolver {
    fn resolve(&self, path: &str) -> Result<String, InkyError>;
}

/// Resolves includes from the filesystem, relative to a base path.
pub struct FileIncludeResolver {
    base_path: PathBuf,
}

impl FileIncludeResolver {
    pub fn new(base_path: impl Into<PathBuf>) -> Self {
        Self {
            base_path: base_path.into(),
        }
    }
}

impl IncludeResolver for FileIncludeResolver {
    fn resolve(&self, path: &str) -> Result<String, InkyError> {
        let full_path = self.base_path.join(path);
        std::fs::read_to_string(&full_path).map_err(|e| {
            InkyError::Include(format!(
                "Failed to include '{}' (resolved to '{}'): {}",
                path,
                full_path.display(),
                e
            ))
        })
    }
}

const MAX_INCLUDE_DEPTH: usize = 10;

/// One attribute: a name and a value in double or in single quotes.
static ATTRIBUTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(\w[\w-]*)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

/// A `$name$` or `$name|default$` placeholder.
static PLACEHOLDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$(\w[\w-]*)(?:\|([^$]*))?\$").unwrap());

/// A `<layout ...>` tag and everything after it.
static LAYOUT_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<layout\s+((?:[^>]*?))\s*>(.*)"#).unwrap());

/// `<yield>`, `<yield/>` or `<yield />`.
static YIELD_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<yield\s*/?\s*>").unwrap());

/// `<include ...>` or `<include ... />`, with any attributes.
static INCLUDE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<include\s+((?:[^>]*?))\s*/?\s*>"#).unwrap());

/// The opening tag of a custom component: `<ink-NAME ...>`.
static COMPONENT_OPEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<ink-([\w][\w-]*)(\s[^>]*)?>").unwrap());

/// A self-closing custom component: `<ink-NAME ... />`.
static COMPONENT_SELF_CLOSING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<ink-([\w][\w-]*)(\s[^>]*)?\s*/>").unwrap());

/// Parse attributes from a tag string like `src="foo" title='bar'`.
/// A value is in double or in single quotes. Returns a Vec of (name, value) pairs.
fn parse_attributes(attrs_str: &str) -> Vec<(String, String)> {
    ATTRIBUTE
        .captures_iter(attrs_str)
        .map(|cap| {
            let value = cap.get(2).or_else(|| cap.get(3)).map_or("", |m| m.as_str());
            (cap[1].to_string(), value.to_string())
        })
        .collect()
}

/// Replace `$name$` and `$name|default$` variable placeholders in content with provided values.
/// If a variable is not provided and has a default (e.g. `$title|Untitled$`), the default is used.
/// If a variable is not provided and has no default (e.g. `$title$`), it is left as-is.
///
/// The content is read once, so a value is never read again as a placeholder.
fn replace_variables(content: &str, vars: &[(String, String)]) -> String {
    let mut result = String::with_capacity(content.len());
    let mut pos = 0;

    while let Some(caps) = PLACEHOLDER.captures_at(content, pos) {
        let whole = caps.get(0).unwrap();
        let provided = vars.iter().find(|(name, _)| name == &caps[1]);
        let replacement = match (provided, caps.get(2)) {
            (Some((_, value)), _) => Some(value.as_str()),
            (None, Some(default)) => Some(default.as_str()),
            (None, None) => None,
        };

        match replacement {
            Some(text) => {
                result.push_str(&content[pos..whole.start()]);
                result.push_str(text);
                pos = whole.end();
            }
            // Not a variable: a dollar amount, or a name nobody gave a value.
            // Its closing `$` can open the next placeholder, so stop before it.
            None => {
                result.push_str(&content[pos..whole.end() - 1]);
                pos = whole.end() - 1;
            }
        }
    }

    result.push_str(&content[pos..]);
    result
}

/// Process a layout declaration and inject content into the layout.
///
/// If the template starts with `<layout src="...">`, the layout file is loaded and
/// the template content replaces the `<yield>` tag in the layout. The `<layout>` tag
/// is stripped from the content before injection.
///
/// Additional attributes on the `<layout>` tag (besides `src`) are passed as variables
/// and replace `$name$` placeholders in the layout file.
///
/// If no `<layout>` tag is found, the content is returned as-is.
pub fn process_layout(html: &str, base_path: &Path) -> Result<String, InkyError> {
    process_layout_with_resolver(html, &FileIncludeResolver::new(base_path))
}

/// Process a layout declaration with a custom resolver: the layout file is
/// read through it, as includes and custom components are.
pub fn process_layout_with_resolver(
    html: &str,
    resolver: &dyn IncludeResolver,
) -> Result<String, InkyError> {
    if let Some(caps) = LAYOUT_TAG.captures(html) {
        let attrs_str = &caps[1];
        let content = caps[2].trim();

        let attrs = parse_attributes(attrs_str);
        let layout_src = attrs
            .iter()
            .find(|(name, _)| name == "src")
            .map(|(_, v)| v.clone())
            .ok_or_else(|| InkyError::Include("Layout tag is missing src attribute".to_string()))?;

        // Collect variables (all attributes except src)
        let vars: Vec<(String, String)> = attrs
            .into_iter()
            .filter(|(name, _)| name != "src")
            .collect();

        let layout_html = resolver
            .resolve(&layout_src)
            .map_err(|e| InkyError::Include(load_failure("load layout", &layout_src, e)))?;

        // Replace $name$ variables in the layout
        let layout_html = replace_variables(&layout_html, &vars);

        // Replace <yield>, <yield/>, or <yield /> in the layout with the content
        if !YIELD_TAG.is_match(&layout_html) {
            return Err(InkyError::Include(format!(
                "Layout '{}' does not contain a <yield> tag",
                layout_src
            )));
        }

        Ok(YIELD_TAG
            .replace(&layout_html, regex::NoExpand(content))
            .to_string())
    } else {
        Ok(html.to_string())
    }
}

/// The message for a file that is not an include and could not be read:
/// `Failed to {what} '{src}'` and the reason. A resolver reports the file as
/// an include that failed; what it says after that (where it looked, and why
/// it failed) is kept.
pub(crate) fn load_failure(what: &str, src: &str, err: InkyError) -> String {
    let message = err.to_string();
    let reason = match message.strip_prefix(&format!("Failed to include '{src}'")) {
        Some(rest) => rest.to_string(),
        None => format!(": {message}"),
    };
    format!("Failed to {what} '{src}'{reason}")
}

/// Process all `<include src="...">` and `<include src="..." />` tags in the HTML,
/// replacing them with the content of the referenced files.
///
/// Includes are resolved recursively (included files may themselves contain includes),
/// up to a maximum depth to prevent infinite loops.
pub fn process_includes(html: &str, base_path: &Path) -> Result<String, InkyError> {
    let resolver = FileIncludeResolver::new(base_path);
    process_includes_recursive(html, &resolver, 0)
}

/// Process includes with a custom resolver (useful for testing).
pub fn process_includes_with_resolver(
    html: &str,
    resolver: &dyn IncludeResolver,
) -> Result<String, InkyError> {
    process_includes_recursive(html, resolver, 0)
}

fn process_includes_recursive(
    html: &str,
    resolver: &dyn IncludeResolver,
    depth: usize,
) -> Result<String, InkyError> {
    if depth >= MAX_INCLUDE_DEPTH {
        return Err(InkyError::Include(format!(
            "Maximum include depth ({}) exceeded — check for circular includes",
            MAX_INCLUDE_DEPTH
        )));
    }

    if !INCLUDE_TAG.is_match(html) {
        return Ok(html.to_string());
    }

    let mut result = html.to_string();

    // Process one include at a time to handle nested includes correctly
    while let Some(caps) = INCLUDE_TAG.captures(&result) {
        let full_match = caps.get(0).unwrap();
        let attrs_str = &caps[1];

        let attrs = parse_attributes(attrs_str);
        let src = attrs
            .iter()
            .find(|(name, _)| name == "src")
            .map(|(_, v)| v.clone())
            .ok_or_else(|| {
                InkyError::Include("Include tag is missing src attribute".to_string())
            })?;

        let vars: Vec<(String, String)> = attrs
            .into_iter()
            .filter(|(name, _)| name != "src")
            .collect();

        let content = resolver.resolve(&src)?;
        let content = replace_variables(&content, &vars);

        // For nested includes, resolve relative to the included file's directory
        let included_path = Path::new(&src);
        let nested_content = if let Some(parent) = included_path.parent() {
            if parent.as_os_str().is_empty() {
                process_includes_recursive(&content, resolver, depth + 1)?
            } else {
                // The included file names its own includes from its directory.
                let nested_resolver = NestedResolver::new(resolver, &parent.to_string_lossy());
                process_includes_recursive(&content, &nested_resolver, depth + 1)?
            }
        } else {
            process_includes_recursive(&content, resolver, depth + 1)?
        };

        let start = full_match.start();
        let end = full_match.end();
        result = format!("{}{}{}", &result[..start], nested_content, &result[end..]);
    }

    Ok(result)
}

/// A resolver that prepends a prefix path for resolving nested includes.
pub(crate) struct NestedResolver<'a> {
    parent: &'a dyn IncludeResolver,
    prefix: String,
}

impl<'a> NestedResolver<'a> {
    /// The files of one directory of `parent`.
    pub(crate) fn new(parent: &'a dyn IncludeResolver, directory: &str) -> Self {
        Self {
            parent,
            prefix: directory.to_string(),
        }
    }
}

impl<'a> IncludeResolver for NestedResolver<'a> {
    fn resolve(&self, path: &str) -> Result<String, InkyError> {
        let prefixed = format!("{}/{}", self.prefix, path);
        self.parent.resolve(&prefixed)
    }
}

/// Process custom component tags (`<ink-NAME>`) by resolving them to partials.
///
/// Tags like `<ink-card title="Hello">content</ink-card>` are resolved to
/// the file `{components_dir}/card.html`, with attributes passed as variables
/// and inner content injected via `<yield>`.
pub fn process_custom_components(
    html: &str,
    base_path: &Path,
    components_dir: &str,
) -> Result<String, InkyError> {
    let components_path = Path::new(components_dir);
    let resolved = if components_path.is_absolute() {
        components_path.to_path_buf()
    } else {
        base_path.join(components_dir)
    };
    let resolver = FileIncludeResolver::new(resolved);
    process_custom_components_with_resolver(html, &resolver)
}

/// Process custom components with a custom resolver (useful for testing).
pub fn process_custom_components_with_resolver(
    html: &str,
    resolver: &dyn IncludeResolver,
) -> Result<String, InkyError> {
    process_custom_components_recursive(html, resolver, 0)
}

fn process_custom_components_recursive(
    html: &str,
    resolver: &dyn IncludeResolver,
    depth: usize,
) -> Result<String, InkyError> {
    if depth >= MAX_INCLUDE_DEPTH {
        return Err(InkyError::Include(format!(
            "Maximum custom component depth ({}) exceeded — check for circular components",
            MAX_INCLUDE_DEPTH
        )));
    }

    let mut result = html.to_string();

    loop {
        // Try self-closing first: <ink-card title="Hello" />
        if let Some(caps) = COMPONENT_SELF_CLOSING.captures(&result) {
            let full = caps.get(0).unwrap();
            let name = &caps[1];
            let attrs_str = caps.get(2).map(|m| m.as_str()).unwrap_or("");

            let resolved = resolve_component(name, attrs_str, "", resolver, depth)?;
            result = format!(
                "{}{}{}",
                &result[..full.start()],
                resolved,
                &result[full.end()..]
            );
            continue;
        }

        // Try opening tag with body: <ink-card>...</ink-card>
        if let Some(caps) = COMPONENT_OPEN.captures(&result) {
            let full = caps.get(0).unwrap();
            let name = caps[1].to_string();
            let attrs_str = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();

            // Find matching closing tag with depth tracking
            let close_tag = format!("</ink-{}>", name);

            let mut depth_count = 1;
            let mut pos = full.end();
            let close_end;

            loop {
                // The next opening tag of the same component, and the next
                // closing tag.
                let next_open = COMPONENT_OPEN
                    .captures_iter(&result[pos..])
                    .find(|open| open[1] == name)
                    .map(|open| open.get(0).unwrap())
                    .map(|m| (pos + m.start(), pos + m.end()));
                let next_close = result[pos..]
                    .find(&close_tag)
                    .map(|at| (pos + at, pos + at + close_tag.len()));

                match (next_open, next_close) {
                    (Some((os, oe)), Some((cs, ce))) => {
                        if cs < os {
                            depth_count -= 1;
                            if depth_count == 0 {
                                close_end = ce;
                                break;
                            }
                            pos = ce;
                        } else {
                            depth_count += 1;
                            pos = oe;
                        }
                    }
                    (None, Some((_cs, ce))) => {
                        depth_count -= 1;
                        if depth_count == 0 {
                            close_end = ce;
                            break;
                        }
                        pos = ce;
                    }
                    _ => {
                        return Err(InkyError::Include(format!(
                            "Missing closing tag {} for custom component",
                            close_tag
                        )));
                    }
                }
            }

            let inner_content = &result[full.end()..close_end - close_tag.len()];
            let resolved =
                resolve_component(&name, &attrs_str, inner_content.trim(), resolver, depth)?;
            result = format!(
                "{}{}{}",
                &result[..full.start()],
                resolved,
                &result[close_end..]
            );
            continue;
        }

        // No more ink- tags
        break;
    }

    Ok(result)
}

/// Resolve a single custom component: load partial, replace variables and yield.
fn resolve_component(
    name: &str,
    attrs_str: &str,
    inner_content: &str,
    resolver: &dyn IncludeResolver,
    depth: usize,
) -> Result<String, InkyError> {
    let file_name = format!("{}.inky", name);
    let template = resolver.resolve(&file_name).map_err(|_| {
        InkyError::Include(format!(
            "Custom component <ink-{}> not found: could not load '{}'. Create this file in your components directory.",
            name, file_name
        ))
    })?;

    let attrs = parse_attributes(attrs_str);
    let template = replace_variables(&template, &attrs);

    // Replace <yield> with inner content
    let resolved = YIELD_TAG
        .replace_all(&template, regex::NoExpand(inner_content))
        .to_string();

    // Recursively process any nested ink- tags in the result
    process_custom_components_recursive(&resolved, resolver, depth + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Test resolver that uses an in-memory map.
    struct MapResolver {
        files: HashMap<String, String>,
    }

    impl IncludeResolver for MapResolver {
        fn resolve(&self, path: &str) -> Result<String, InkyError> {
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| InkyError::Include(format!("File not found: {}", path)))
        }
    }

    #[test]
    fn test_no_includes() {
        let resolver = MapResolver {
            files: HashMap::new(),
        };
        let html = "<p>Hello world</p>";
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, html);
    }

    #[test]
    fn test_simple_include() {
        let mut files = HashMap::new();
        files.insert("header.inky".to_string(), "<h1>Header</h1>".to_string());
        let resolver = MapResolver { files };

        let html = r#"<include src="header.inky">
<p>Body</p>"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<h1>Header</h1>\n<p>Body</p>");
    }

    #[test]
    fn test_self_closing_include() {
        let mut files = HashMap::new();
        files.insert("footer.inky".to_string(), "<p>Footer</p>".to_string());
        let resolver = MapResolver { files };

        let html = r#"<p>Body</p>
<include src="footer.inky" />"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<p>Body</p>\n<p>Footer</p>");
    }

    #[test]
    fn test_multiple_includes() {
        let mut files = HashMap::new();
        files.insert("header.inky".to_string(), "<h1>Header</h1>".to_string());
        files.insert("footer.inky".to_string(), "<p>Footer</p>".to_string());
        let resolver = MapResolver { files };

        let html = r#"<include src="header.inky">
<p>Body</p>
<include src="footer.inky">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<h1>Header</h1>\n<p>Body</p>\n<p>Footer</p>");
    }

    #[test]
    fn test_nested_includes() {
        let mut files = HashMap::new();
        files.insert(
            "wrapper.inky".to_string(),
            r#"<div><include src="inner.inky"></div>"#.to_string(),
        );
        files.insert("inner.inky".to_string(), "<span>nested</span>".to_string());
        let resolver = MapResolver { files };

        let html = r#"<include src="wrapper.inky">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<div><span>nested</span></div>");
    }

    #[test]
    fn test_missing_include_errors() {
        let resolver = MapResolver {
            files: HashMap::new(),
        };
        let html = r#"<include src="nonexistent.inky">"#;
        let result = process_includes_with_resolver(html, &resolver);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("nonexistent.inky"));
    }

    #[test]
    fn test_layout_no_declaration() {
        let html = "<p>No layout here</p>";
        let result = process_layout(html, Path::new(".")).unwrap();
        assert_eq!(result, html);
    }

    #[test]
    fn test_max_depth_protection() {
        let mut files = HashMap::new();
        // Create a circular include
        files.insert(
            "a.inky".to_string(),
            r#"<include src="b.inky">"#.to_string(),
        );
        files.insert(
            "b.inky".to_string(),
            r#"<include src="a.inky">"#.to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="a.inky">"#;
        let result = process_includes_with_resolver(html, &resolver);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Maximum include depth"));
    }

    #[test]
    fn test_include_with_variables() {
        let mut files = HashMap::new();
        files.insert(
            "greeting.inky".to_string(),
            "<h1>Hello, $name$!</h1><p>Your role: $role$</p>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="greeting.inky" name="Alice" role="admin">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<h1>Hello, Alice!</h1><p>Your role: admin</p>");
    }

    #[test]
    fn test_include_variables_unreplaced_stay() {
        let mut files = HashMap::new();
        files.insert(
            "greeting.inky".to_string(),
            "<h1>$name$</h1><p>$missing$</p>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="greeting.inky" name="Bob">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<h1>Bob</h1><p>$missing$</p>");
    }

    #[test]
    fn test_include_no_variables() {
        let mut files = HashMap::new();
        files.insert(
            "plain.inky".to_string(),
            "<p>No variables here</p>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="plain.inky">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<p>No variables here</p>");
    }

    #[test]
    fn test_variable_default_used_when_not_provided() {
        let mut files = HashMap::new();
        files.insert(
            "page.inky".to_string(),
            "<title>$title|Untitled$</title>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="page.inky">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<title>Untitled</title>");
    }

    #[test]
    fn test_variable_default_overridden_when_provided() {
        let mut files = HashMap::new();
        files.insert(
            "page.inky".to_string(),
            "<title>$title|Untitled$</title>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="page.inky" title="Welcome!">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<title>Welcome!</title>");
    }

    #[test]
    fn test_variable_empty_default() {
        let mut files = HashMap::new();
        files.insert(
            "page.inky".to_string(),
            "<span>$preheader|$</span>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="page.inky">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<span></span>");
    }

    #[test]
    fn test_variable_empty_default_overridden() {
        let mut files = HashMap::new();
        files.insert(
            "page.inky".to_string(),
            "<span>$preheader|$</span>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="page.inky" preheader="Preview text">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<span>Preview text</span>");
    }

    #[test]
    fn test_mixed_defaults_and_no_defaults() {
        let mut files = HashMap::new();
        files.insert(
            "page.inky".to_string(),
            "<title>$title|Default Title$</title><h1>$heading$</h1><p>$footer|© 2026$</p>"
                .to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<include src="page.inky" heading="Hello">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(
            result,
            "<title>Default Title</title><h1>Hello</h1><p>© 2026</p>"
        );
    }

    // --- Custom component tests ---

    #[test]
    fn test_custom_component_basic() {
        let mut files = HashMap::new();
        files.insert(
            "card.inky".to_string(),
            "<div class=\"card\"><h2>$title$</h2></div>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-card title="Hello" />"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, r#"<div class="card"><h2>Hello</h2></div>"#);
    }

    #[test]
    fn test_custom_component_with_body() {
        let mut files = HashMap::new();
        files.insert(
            "card.inky".to_string(),
            "<div class=\"card\"><h2>$title$</h2><yield></div>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-card title="Hello"><p>Card body</p></ink-card>"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(
            result,
            r#"<div class="card"><h2>Hello</h2><p>Card body</p></div>"#
        );
    }

    #[test]
    fn test_custom_component_self_closing() {
        let mut files = HashMap::new();
        files.insert(
            "divider.inky".to_string(),
            "<hr class=\"$color|gray$\">".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-divider color="red" />"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, r#"<hr class="red">"#);
    }

    #[test]
    fn test_custom_component_defaults() {
        let mut files = HashMap::new();
        files.insert(
            "badge.inky".to_string(),
            "<span class=\"badge $color|blue$\">$text|New$</span>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-badge />"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, r#"<span class="badge blue">New</span>"#);
    }

    #[test]
    fn test_custom_component_nested() {
        let mut files = HashMap::new();
        files.insert(
            "card.inky".to_string(),
            "<div class=\"card\"><yield></div>".to_string(),
        );
        files.insert(
            "badge.inky".to_string(),
            "<span class=\"badge\">$text$</span>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-card><ink-badge text="New" /></ink-card>"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(
            result,
            r#"<div class="card"><span class="badge">New</span></div>"#
        );
    }

    #[test]
    fn test_custom_component_nested_same_type() {
        let mut files = HashMap::new();
        files.insert(
            "box.inky".to_string(),
            "<div class=\"box $style|plain$\"><yield></div>".to_string(),
        );
        let resolver = MapResolver { files };

        let html =
            r#"<ink-box style="outer"><ink-box style="inner"><p>Content</p></ink-box></ink-box>"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(
            result,
            r#"<div class="box outer"><div class="box inner"><p>Content</p></div></div>"#
        );
    }

    #[test]
    fn test_custom_component_missing_file() {
        let resolver = MapResolver {
            files: HashMap::new(),
        };

        let html = r#"<ink-missing />"#;
        let result = process_custom_components_with_resolver(html, &resolver);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("ink-missing"));
    }

    #[test]
    fn test_custom_component_circular_depth() {
        let mut files = HashMap::new();
        files.insert(
            "loop.inky".to_string(),
            "<div><ink-loop /></div>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-loop />"#;
        let result = process_custom_components_with_resolver(html, &resolver);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Maximum custom component depth"));
    }

    #[test]
    fn test_custom_component_alongside_html() {
        let mut files = HashMap::new();
        files.insert(
            "alert.inky".to_string(),
            "<div class=\"alert\">$message$</div>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<h1>Title</h1><ink-alert message="Warning!" /><p>Footer</p>"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(
            result,
            r#"<h1>Title</h1><div class="alert">Warning!</div><p>Footer</p>"#
        );
    }

    #[test]
    fn test_custom_component_no_ink_tags() {
        let resolver = MapResolver {
            files: HashMap::new(),
        };

        let html = "<p>No custom components here</p>";
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, html);
    }

    #[test]
    fn missing_layout_error_message_and_variant() {
        let dir = std::env::temp_dir().join("inky-e5-layout");
        std::fs::create_dir_all(&dir).unwrap();
        let err = process_layout(r#"<layout src="nope.html"><p>x</p>"#, &dir).unwrap_err();
        assert!(matches!(err, crate::InkyError::Include(_)));
        let msg = err.to_string();
        assert!(
            msg.starts_with("Failed to load layout 'nope.html'"),
            "message changed: {msg}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_layout_is_loaded_through_the_resolver() {
        let mut files = HashMap::new();
        files.insert(
            "shell.inky".to_string(),
            "<body><h1>$title$</h1><yield></body>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<layout src="shell.inky" title="News"><p>Body</p>"#;
        let result = process_layout_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<body><h1>News</h1><p>Body</p></body>");
    }

    #[test]
    fn a_layout_the_resolver_does_not_have_is_named_in_the_error() {
        let resolver = MapResolver {
            files: HashMap::new(),
        };
        let err = process_layout_with_resolver(r#"<layout src="nope.inky"><p>x</p>"#, &resolver)
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "Failed to load layout 'nope.inky': File not found: nope.inky"
        );
    }

    #[test]
    fn a_missing_layout_file_error_gives_the_path_and_the_reason_once() {
        let dir = std::env::temp_dir().join("inky-layout-missing-file");
        std::fs::create_dir_all(&dir).unwrap();
        let msg = process_layout(r#"<layout src="nope.html"><p>x</p>"#, &dir)
            .unwrap_err()
            .to_string();
        let expected = format!(
            "Failed to load layout 'nope.html' (resolved to '{}'): ",
            dir.join("nope.html").display()
        );
        assert!(msg.starts_with(&expected), "{msg}");
        assert!(!msg.contains("Failed to include"), "{msg}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn include_depth_error_message_preserved() {
        struct Loop;
        impl IncludeResolver for Loop {
            fn resolve(&self, _path: &str) -> Result<String, crate::InkyError> {
                Ok(r#"<include src="again.html">"#.to_string())
            }
        }
        let err = process_includes_with_resolver(r#"<include src="a.html">"#, &Loop).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Maximum include depth (10) exceeded — check for circular includes"
        );
    }

    #[test]
    fn test_custom_component_partial_contains_include() {
        let mut files = HashMap::new();
        files.insert(
            "wrapper.inky".to_string(),
            "<div><include src=\"inner.html\"></div>".to_string(),
        );
        let resolver = MapResolver { files };

        // Custom components don't resolve <include> tags — that's a separate step
        let html = r#"<ink-wrapper />"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, r#"<div><include src="inner.html"></div>"#);
    }

    // --- Regex replacement-string expansion ("$N") regression tests ---

    #[test]
    fn yield_content_with_dollar_amounts_survives() {
        let dir = std::env::temp_dir().join("inky-yield-dollar");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("layout.html"),
            "<html><body><yield /></body></html>",
        )
        .unwrap();
        let out = process_layout(
            "<layout src=\"layout.html\"><p>Total: $17.00 and $5</p></layout>",
            &dir,
        )
        .unwrap();
        assert!(
            out.contains("Total: $17.00 and $5"),
            "dollar content mangled: {out}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn layout_variable_value_with_dollar_survives() {
        let dir = std::env::temp_dir().join("inky-var-dollar");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("layout.html"),
            "<html><head><title>$title$</title></head><body><yield /></body></html>",
        )
        .unwrap();
        let out = process_layout(
            "<layout src=\"layout.html\" title=\"Sale: save $10\"><p>x</p></layout>",
            &dir,
        )
        .unwrap();
        assert!(
            out.contains("Sale: save $10"),
            "variable value mangled: {out}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn include_variable_value_with_dollar_survives() {
        let mut files = HashMap::new();
        files.insert("greeting.inky".to_string(), "<p>$msg$</p>".to_string());
        let resolver = MapResolver { files };

        let html = r#"<include src="greeting.inky" msg="Save $5 today">"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, "<p>Save $5 today</p>");
    }

    #[test]
    fn include_src_in_single_quotes_is_read() {
        let mut files = HashMap::new();
        files.insert("header.inky".to_string(), "<h1>Header</h1>".to_string());
        let resolver = MapResolver { files };

        let result = process_includes_with_resolver("<include src='header.inky'>", &resolver);
        assert_eq!(result.unwrap(), "<h1>Header</h1>");
    }

    #[test]
    fn include_variable_in_single_quotes_keeps_its_double_quotes() {
        let mut files = HashMap::new();
        files.insert("greeting.inky".to_string(), "<p>$msg$</p>".to_string());
        let resolver = MapResolver { files };

        let html = r#"<include src="greeting.inky" msg='Say "hi"'>"#;
        let result = process_includes_with_resolver(html, &resolver).unwrap();
        assert_eq!(result, r#"<p>Say "hi"</p>"#);
    }

    #[test]
    fn custom_component_attribute_in_single_quotes_is_read() {
        let mut files = HashMap::new();
        files.insert("card.inky".to_string(), "<h2>$title$</h2>".to_string());
        let resolver = MapResolver { files };

        let result =
            process_custom_components_with_resolver("<ink-card title='Hello' />", &resolver);
        assert_eq!(result.unwrap(), "<h2>Hello</h2>");
    }

    #[test]
    fn a_variable_value_is_not_read_again_as_a_placeholder() {
        let vars = vec![
            ("first".to_string(), "$second$".to_string()),
            ("second".to_string(), "two".to_string()),
            ("third".to_string(), "$price|none$".to_string()),
        ];
        let result = replace_variables("$first$ / $second$ / $third$", &vars);
        assert_eq!(result, "$second$ / two / $price|none$");
    }

    #[test]
    fn variables_and_defaults_in_one_text() {
        let vars = vec![("name".to_string(), "Ada".to_string())];
        let result = replace_variables("$name$, $name|you$, $role|guest$, $other$, $5", &vars);
        assert_eq!(result, "Ada, Ada, guest, $other$, $5");
    }

    #[test]
    fn a_dollar_amount_next_to_a_placeholder_does_not_hide_it() {
        let vars = vec![("name".to_string(), "Ada".to_string())];
        assert_eq!(replace_variables("$5$name$", &vars), "$5Ada");
        assert_eq!(replace_variables("$5$tier|free$", &vars), "$5free");
    }

    #[test]
    fn custom_component_yield_body_with_dollar_survives() {
        let mut files = HashMap::new();
        files.insert(
            "card.inky".to_string(),
            "<div class=\"card\"><yield></div>".to_string(),
        );
        let resolver = MapResolver { files };

        let html = r#"<ink-card><p>Total: $17.00 and $5</p></ink-card>"#;
        let result = process_custom_components_with_resolver(html, &resolver).unwrap();
        assert_eq!(
            result,
            r#"<div class="card"><p>Total: $17.00 and $5</p></div>"#
        );
    }
}
