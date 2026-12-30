use std::sync::LazyLock;

use css_inline::CssInliner;
use regex::Regex;

use crate::include::{FileIncludeResolver, IncludeResolver};
use crate::InkyError;

/// Inline CSS into element `style=""` attributes.
///
/// Resolves both `<style>` blocks and `<link rel="stylesheet" href="...">` tags.
/// Media queries and other at-rules that can't be inlined are preserved
/// in a `<style>` block in the `<head>`.
///
/// `base_path` is the directory used to resolve relative `href` paths in
/// `<link>` tags. If `None`, link tags with relative paths won't resolve.
pub fn inline_css(html: &str, base_path: Option<&std::path::Path>) -> Result<String, InkyError> {
    match base_path {
        Some(base) => inline_css_with_files(html, Some(&FileIncludeResolver::new(base))),
        None => inline_css_with_files(html, None),
    }
}

/// [`inline_css`] with the linked stylesheets read through a resolver.
pub fn inline_css_with_files(
    html: &str,
    files: Option<&dyn IncludeResolver>,
) -> Result<String, InkyError> {
    // Resolve <link rel="stylesheet"> tags to inline <style> blocks ourselves,
    // rather than relying on css_inline's file URL resolution which breaks on Windows.
    let html = resolve_link_tags(html, files);

    let inliner = CssInliner::options()
        .keep_style_tags(false)
        .keep_link_tags(false)
        .keep_at_rules(true)
        .inline_style_tags(true)
        .minify_css(true)
        .build();
    let result = inliner
        .inline(&html)
        .map_err(|e| InkyError::CssInline(e.to_string()))?;

    // What is left stays in the `<head>`: Gmail reads a `<style>` block
    // there and not one in the `<body>`, so the rules for small screens
    // must not move behind the content.
    Ok(move_styles_to_head_end(&result))
}

/// Replace `<link rel="stylesheet" href="...">` tags with inline `<style>` blocks
/// by reading the referenced CSS files through the resolver.
fn resolve_link_tags(html: &str, files: Option<&dyn IncludeResolver>) -> String {
    let Some(files) = files else {
        return html.to_string();
    };

    let link_re = Regex::new(r#"(?i)<link\s+[^>]*rel\s*=\s*["']stylesheet["'][^>]*>"#).unwrap();
    let href_re = Regex::new(r#"href\s*=\s*["']([^"']+)["']"#).unwrap();

    link_re
        .replace_all(html, |caps: &regex::Captures| {
            let full = &caps[0];
            if let Some(href_cap) = href_re.captures(full) {
                let href = &href_cap[1];
                // Skip absolute URLs
                if href.starts_with("http://") || href.starts_with("https://") {
                    return full.to_string();
                }
                match files.resolve(href) {
                    Ok(css) => format!("<style type=\"text/css\">{}</style>", css),
                    Err(_) => full.to_string(),
                }
            } else {
                full.to_string()
            }
        })
        .to_string()
}

/// Put the `<style>` blocks that inlining left over at the end of the
/// `<head>`. The inliner writes them at its start, before the charset, and
/// a browser looks for the charset in the first 1024 bytes only.
///
/// A style block inside a conditional comment stays where it is: its rules
/// are for one client only.
fn move_styles_to_head_end(html: &str) -> String {
    static BLOCK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?si)<!--\[if[^\]]*\]>.*?<!\[endif\]-->|<style[^>]*>.*?</style>").unwrap()
    });
    let is_style = |block: &str| block[..6].eq_ignore_ascii_case("<style");

    let Some(head_start) = html.find("<head") else {
        return html.to_string();
    };
    let Some(head_end) = html[head_start..].find("</head>").map(|i| head_start + i) else {
        return html.to_string();
    };
    let head = &html[head_start..head_end];

    let styles: String = BLOCK
        .find_iter(head)
        .map(|block| block.as_str())
        .filter(|block| is_style(block))
        .collect();
    if styles.is_empty() {
        return html.to_string();
    }
    let rest = BLOCK.replace_all(head, |caps: &regex::Captures| {
        if is_style(&caps[0]) {
            String::new()
        } else {
            caps[0].to_string()
        }
    });

    format!("{}{rest}{styles}{}", &html[..head_start], &html[head_end..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_basic() {
        let html = r#"<html><head><style>.red { color: red; }</style></head><body><p class="red">Hello</p></body></html>"#;
        let result = inline_css(html, None).unwrap();
        assert!(result.contains("style=\"color: red;\"") || result.contains("style=\"color:red\""));
        assert!(result.contains("Hello"));
    }

    #[test]
    fn test_inline_preserves_media_queries() {
        let html = r#"<html><head><style>
            .red { color: red; }
            @media only screen and (max-width: 596px) {
                .small-float-center { margin: 0 auto; }
            }
        </style></head><body><p class="red">Hello</p></body></html>"#;
        let result = inline_css(html, None).unwrap();
        assert!(result.contains("color: red") || result.contains("color:red"));
    }

    // Gmail reads a `<style>` block in the `<head>` and not one in the `<body>`.
    #[test]
    fn the_rules_that_cannot_be_inlined_stay_in_the_head() {
        let html = r#"<html><head><style>.red{color:red} @media (max-width:596px){.red{color:blue!important}}</style></head><body><p class="red">Hello</p></body></html>"#;
        let result = inline_css(html, None).unwrap();
        let (head, body) = result.split_at(result.find("</head>").unwrap());
        assert!(head.contains("@media (max-width:596px)"), "{result}");
        assert!(!body.contains("<style"), "{result}");
    }

    #[test]
    fn test_inline_from_css_file() {
        // Write a temp CSS file
        let dir = std::env::temp_dir().join("inky_test_inline");
        std::fs::create_dir_all(&dir).unwrap();
        let css_path = dir.join("test.css");
        std::fs::write(&css_path, ".blue { color: blue; }").unwrap();

        let html = r#"<html><head><link rel="stylesheet" href="test.css"></head><body><p class="blue">Hello</p></body></html>"#;
        let result = inline_css(html, Some(&dir)).unwrap();
        assert!(result.contains("color: blue") || result.contains("color:blue"));

        // Cleanup
        let _ = std::fs::remove_dir_all(&dir);
    }
}
