use scraper::{Html, Node};

/// Convert HTML email output to plain text suitable for multipart email.
pub fn html_to_plain_text(html: &str) -> String {
    let document = Html::parse_document(html);
    let mut ctx = Context::default();
    process_node(document.root_element().id(), &document, &mut ctx);
    let raw = ctx.output;
    let wrapped = word_wrap(&raw, 78);
    collapse_blank_lines(&trim_line_ends(&wrapped))
}

#[derive(Default)]
struct Context {
    output: String,
    ol_counter: Vec<usize>,
    in_pre: bool,
}

impl Context {
    fn push(&mut self, s: &str) {
        self.output.push_str(s);
    }

    /// Add text of the email. A space at the start of a line, or after
    /// another space, is the space between two tags of the source: it is
    /// not written.
    fn push_text(&mut self, text: &str) {
        let text = if self.output.is_empty() || self.output.ends_with(['\n', ' ']) {
            text.trim_start_matches(' ')
        } else {
            text
        };
        self.output.push_str(text);
    }

    fn ensure_blank_line(&mut self) {
        self.trim_spaces();
        if self.output.is_empty() {
            return;
        }
        if !self.output.ends_with("\n\n") {
            if self.output.ends_with('\n') {
                self.output.push('\n');
            } else {
                self.output.push_str("\n\n");
            }
        }
    }

    /// Take the spaces off the end: the space between two tags in the
    /// source is not the start of a line.
    fn trim_spaces(&mut self) {
        let length = self.output.trim_end_matches(' ').len();
        self.output.truncate(length);
    }

    fn ensure_newline(&mut self) {
        self.trim_spaces();
        if !self.output.is_empty() && !self.output.ends_with('\n') {
            self.output.push('\n');
        }
    }
}

/// The characters with no width that pad a preheader. They are not text.
fn is_padding(c: char) -> bool {
    matches!(c, '\u{34f}' | '\u{200b}' | '\u{200c}' | '\u{feff}')
}

fn has_class(el: &scraper::node::Element, name: &str) -> bool {
    el.classes().any(|class| class == name)
}

/// A quote: each line of it starts with `> `.
fn quote(node_id: ego_tree::NodeId, doc: &Html, ctx: &mut Context) {
    ctx.ensure_blank_line();
    let mut inner = Context::default();
    process_children(node_id, doc, &mut inner);
    for line in inner.output.trim().lines() {
        ctx.push(&format!("> {}\n", line));
    }
    ctx.push("\n");
}

/// A block: it starts on a line of its own, and what follows it does too.
fn block(node_id: ego_tree::NodeId, doc: &Html, ctx: &mut Context) {
    ctx.ensure_newline();
    process_children(node_id, doc, ctx);
    ctx.ensure_newline();
}

fn process_node(node_id: ego_tree::NodeId, doc: &Html, ctx: &mut Context) {
    let node = doc.tree.get(node_id).unwrap();
    match node.value() {
        Node::Text(text) => {
            if ctx.in_pre {
                ctx.push(text);
            } else {
                // Collapse whitespace. The padding after a preheader is
                // made of characters with no width and of spaces that do
                // not break: it is not text.
                let padded = text.chars().any(is_padding);
                let visible: String = text.chars().filter(|c| !is_padding(*c)).collect();
                let collapsed = collapse_whitespace(&visible);
                if !(padded && collapsed.trim().is_empty()) {
                    ctx.push_text(&collapsed);
                }
            }
        }
        Node::Element(el) => {
            let tag = el.name();
            // Skip invisible elements entirely
            if matches!(tag, "style" | "script" | "head") {
                return;
            }

            match tag {
                "br" => {
                    ctx.push("\n");
                }
                "hr" => {
                    ctx.ensure_blank_line();
                    ctx.push("----------------------------------------\n\n");
                }
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    ctx.ensure_blank_line();
                    let text = extract_text(node_id, doc);
                    let upper = text.trim().to_uppercase();
                    ctx.push(&upper);
                    ctx.push("\n");
                    if tag == "h1" {
                        let underline = "=".repeat(upper.len());
                        ctx.push(&underline);
                        ctx.push("\n");
                    } else if tag == "h2" {
                        let underline = "-".repeat(upper.len());
                        ctx.push(&underline);
                        ctx.push("\n");
                    }
                    ctx.push("\n");
                }
                "p" => {
                    ctx.ensure_blank_line();
                    process_children(node_id, doc, ctx);
                    ctx.ensure_blank_line();
                }
                "a" => {
                    let href = el.attr("href").unwrap_or("");
                    let text = extract_text(node_id, doc);
                    let text = text.trim();
                    if text.is_empty() {
                        if !href.is_empty() {
                            ctx.push(href);
                        }
                    } else if href.is_empty() || href == text {
                        ctx.push(text);
                    } else {
                        ctx.push(&format!("{} ({})", text, href));
                    }
                }
                "img" => {
                    let alt = el.attr("alt").unwrap_or("");
                    if !alt.is_empty() {
                        ctx.push(&format!("[{}]", alt));
                    }
                }
                "ul" => {
                    ctx.ensure_blank_line();
                    process_children(node_id, doc, ctx);
                    ctx.ensure_newline();
                }
                "ol" => {
                    ctx.ensure_blank_line();
                    ctx.ol_counter.push(0);
                    process_children(node_id, doc, ctx);
                    ctx.ol_counter.pop();
                    ctx.ensure_newline();
                }
                "li" => {
                    ctx.ensure_newline();
                    if let Some(counter) = ctx.ol_counter.last_mut() {
                        *counter += 1;
                        let num = *counter;
                        ctx.push(&format!("  {}. ", num));
                    } else {
                        ctx.push("  * ");
                    }
                    process_children(node_id, doc, ctx);
                }
                "blockquote" => quote(node_id, doc, ctx),
                "pre" | "code" => {
                    let was_pre = ctx.in_pre;
                    ctx.in_pre = true;
                    process_children(node_id, doc, ctx);
                    ctx.in_pre = was_pre;
                }
                // The `<blockquote>` and the `<button>` of Inky are tables.
                "table" if has_class(el, "blockquote") => quote(node_id, doc, ctx),
                "table" if has_class(el, "button") => {
                    ctx.ensure_blank_line();
                    process_children(node_id, doc, ctx);
                    ctx.ensure_blank_line();
                }
                "div" if has_class(el, "preheader") => {
                    block(node_id, doc, ctx);
                    ctx.ensure_blank_line();
                }
                "table" if has_class(el, "data-table") => {
                    // A table of data: a line for each row.
                    ctx.trim_spaces();
                    ctx.ensure_blank_line();
                    data_table_rows(node_id, doc, ctx);
                    ctx.ensure_blank_line();
                }
                // The tables of the layout: the content of a cell is a
                // block, so that two cells are not one line.
                "table" | "td" | "th" | "div" | "center" | "section" | "article" | "main"
                | "header" | "footer" | "nav" | "aside" | "figure" | "figcaption" | "details"
                | "summary" => block(node_id, doc, ctx),
                "tr" | "tbody" | "thead" | "tfoot" | "span" | "html" | "body" => {
                    process_children(node_id, doc, ctx);
                }
                _ => {
                    // For any unknown tag, recurse into children
                    process_children(node_id, doc, ctx);
                }
            }
        }
        Node::Document => {
            process_children(node_id, doc, ctx);
        }
        _ => {}
    }
}

/// The rows of a data table, one line each, with ` | ` between the cells.
/// A cell with no text is left out.
fn data_table_rows(node_id: ego_tree::NodeId, doc: &Html, ctx: &mut Context) {
    let node = doc.tree.get(node_id).unwrap();
    for child in node.children() {
        let Some(el) = child.value().as_element() else {
            continue;
        };
        match el.name() {
            "thead" | "tbody" | "tfoot" => data_table_rows(child.id(), doc, ctx),
            "tr" => {
                let cells: Vec<String> = child
                    .children()
                    .filter(|cell| cell.value().is_element())
                    .map(|cell| {
                        let mut text = Context::default();
                        process_children(cell.id(), doc, &mut text);
                        text.output.split_whitespace().collect::<Vec<_>>().join(" ")
                    })
                    .filter(|text| !text.is_empty())
                    .collect();
                if !cells.is_empty() {
                    ctx.ensure_newline();
                    ctx.push(&cells.join(" | "));
                    ctx.push("\n");
                }
            }
            _ => process_node(child.id(), doc, ctx),
        }
    }
}

fn process_children(node_id: ego_tree::NodeId, doc: &Html, ctx: &mut Context) {
    let node = doc.tree.get(node_id).unwrap();
    for child in node.children() {
        process_node(child.id(), doc, ctx);
    }
}

/// Extract all text content from a node and its children (ignoring tags).
fn extract_text(node_id: ego_tree::NodeId, doc: &Html) -> String {
    let mut result = String::new();
    extract_text_inner(node_id, doc, &mut result);
    result
}

fn extract_text_inner(node_id: ego_tree::NodeId, doc: &Html, out: &mut String) {
    let node = doc.tree.get(node_id).unwrap();
    match node.value() {
        Node::Text(text) => {
            out.push_str(&collapse_whitespace(text));
        }
        Node::Element(_) | Node::Document => {
            for child in node.children() {
                extract_text_inner(child.id(), doc, out);
            }
        }
        _ => {}
    }
}

/// One space for each run of white space. A space that does not break
/// (`&nbsp;`) is a space here: plain text has no such thing.
fn collapse_whitespace(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut last_was_ws = false;
    for ch in s.chars() {
        if ch.is_ascii_whitespace() || ch == '\u{a0}' {
            if !last_was_ws {
                result.push(' ');
                last_was_ws = true;
            }
        } else {
            result.push(ch);
            last_was_ws = false;
        }
    }
    result
}

/// Word-wrap text at the given width, preserving existing newlines.
/// Does not break URLs.
fn word_wrap(text: &str, width: usize) -> String {
    let mut result = String::with_capacity(text.len());
    for line in text.split('\n') {
        if line.len() <= width {
            result.push_str(line);
            result.push('\n');
            continue;
        }
        // Don't wrap lines that contain a URL that would be broken
        if is_url_line(line) && !line.contains(' ') {
            result.push_str(line);
            result.push('\n');
            continue;
        }
        wrap_line(line, width, &mut result);
        result.push('\n');
    }
    // Remove the trailing newline we added if original didn't have one
    if !text.ends_with('\n') && result.ends_with('\n') {
        result.pop();
    }
    result
}

fn is_url_line(s: &str) -> bool {
    s.contains("http://") || s.contains("https://")
}

fn wrap_line(line: &str, width: usize, out: &mut String) {
    let words: Vec<&str> = line.split(' ').collect();
    let mut current_len = 0;
    let mut first = true;

    for word in words {
        if word.is_empty() {
            if first {
                first = false;
            } else if current_len < width {
                out.push(' ');
                current_len += 1;
            }
            continue;
        }

        let word_len = word.len();
        if first {
            out.push_str(word);
            current_len = word_len;
            first = false;
        } else if current_len + 1 + word_len <= width {
            out.push(' ');
            out.push_str(word);
            current_len += 1 + word_len;
        } else if is_url(word) {
            // Don't break URLs - put on new line if needed
            if current_len > 0 {
                out.push('\n');
            }
            out.push_str(word);
            current_len = word_len;
        } else {
            out.push('\n');
            out.push_str(word);
            current_len = word_len;
        }
    }
}

fn is_url(s: &str) -> bool {
    s.starts_with("http://")
        || s.starts_with("https://")
        || (s.starts_with('(') && (s.contains("http://") || s.contains("https://")))
}

/// Take the spaces off the end of each line. A line of spaces alone is then
/// an empty line.
fn trim_line_ends(text: &str) -> String {
    text.split('\n')
        .map(|line| line.trim_end_matches(' '))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Collapse runs of more than 2 consecutive newlines down to 2.
fn collapse_blank_lines(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut consecutive_newlines = 0;

    for ch in text.chars() {
        if ch == '\n' {
            consecutive_newlines += 1;
            if consecutive_newlines <= 2 {
                result.push(ch);
            }
        } else {
            consecutive_newlines = 0;
            result.push(ch);
        }
    }

    // No empty line before the first line, and nothing after the last. The
    // first line keeps its indent: it can be an item of a list.
    let trimmed = result.trim_start_matches('\n').trim_end();
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{}\n", trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_paragraph() {
        let html = "<p>Hello, world!</p>";
        let result = html_to_plain_text(html);
        assert!(result.contains("Hello, world!"));
    }

    #[test]
    fn test_multiple_paragraphs() {
        let html = "<p>First paragraph.</p><p>Second paragraph.</p>";
        let result = html_to_plain_text(html);
        assert!(result.contains("First paragraph."));
        assert!(result.contains("Second paragraph."));
        // Should have blank line between paragraphs
        assert!(result.contains("\n\n"));
    }

    #[test]
    fn test_heading_h1() {
        let html = "<h1>Main Title</h1>";
        let result = html_to_plain_text(html);
        assert!(result.contains("MAIN TITLE"));
        assert!(result.contains("=========="));
    }

    #[test]
    fn test_heading_h2() {
        let html = "<h2>Subtitle</h2>";
        let result = html_to_plain_text(html);
        assert!(result.contains("SUBTITLE"));
        assert!(result.contains("--------"));
    }

    #[test]
    fn test_heading_h3() {
        let html = "<h3>Section</h3>";
        let result = html_to_plain_text(html);
        assert!(result.contains("SECTION"));
        // h3 should not have underline
        assert!(!result.contains("==="));
        assert!(!result.contains("---"));
    }

    #[test]
    fn test_link_with_different_text() {
        let html = r#"<a href="https://example.com">Click here</a>"#;
        let result = html_to_plain_text(html);
        assert!(result.contains("Click here (https://example.com)"));
    }

    #[test]
    fn test_link_text_matches_href() {
        let html = r#"<a href="https://example.com">https://example.com</a>"#;
        let result = html_to_plain_text(html);
        assert!(result.contains("https://example.com"));
        // Should NOT duplicate the URL
        assert!(!result.contains("(https://example.com)"));
    }

    #[test]
    fn test_unordered_list() {
        let html = "<ul><li>Apple</li><li>Banana</li><li>Cherry</li></ul>";
        let result = html_to_plain_text(html);
        assert!(result.contains("  * Apple"));
        assert!(result.contains("  * Banana"));
        assert!(result.contains("  * Cherry"));
    }

    #[test]
    fn test_ordered_list() {
        let html = "<ol><li>First</li><li>Second</li><li>Third</li></ol>";
        let result = html_to_plain_text(html);
        assert!(result.contains("  1. First"));
        assert!(result.contains("  2. Second"));
        assert!(result.contains("  3. Third"));
    }

    #[test]
    fn test_image_alt_text() {
        let html = r#"<img alt="A cute cat" src="cat.jpg">"#;
        let result = html_to_plain_text(html);
        assert!(result.contains("[A cute cat]"));
    }

    #[test]
    fn test_image_no_alt() {
        let html = r#"<img src="cat.jpg">"#;
        let result = html_to_plain_text(html);
        // Should not produce [] for empty alt
        assert!(!result.contains("[]"));
    }

    #[test]
    fn test_script_style_stripping() {
        let html = r#"<style>body { color: red; }</style><script>alert('hi');</script><p>Visible text</p>"#;
        let result = html_to_plain_text(html);
        assert!(!result.contains("color: red"));
        assert!(!result.contains("alert"));
        assert!(result.contains("Visible text"));
    }

    #[test]
    fn test_word_wrapping() {
        let long_text = format!(
            "<p>{}</p>",
            "word ".repeat(30) // ~150 chars
        );
        let result = html_to_plain_text(&long_text);
        for line in result.lines() {
            // Allow some tolerance for URLs and edge cases
            if !line.contains("http") {
                assert!(line.len() <= 80, "Line too long ({}): {}", line.len(), line);
            }
        }
    }

    #[test]
    fn test_horizontal_rule() {
        let html = "<p>Above</p><hr><p>Below</p>";
        let result = html_to_plain_text(html);
        assert!(result.contains("----------------------------------------"));
        assert!(result.contains("Above"));
        assert!(result.contains("Below"));
    }

    #[test]
    fn test_blockquote() {
        let html = "<blockquote><p>Quoted text here.</p></blockquote>";
        let result = html_to_plain_text(html);
        assert!(result.contains("> Quoted text here."));
    }

    #[test]
    fn test_nested_inky_tables() {
        let html = r#"
        <table class="container">
          <tbody>
            <tr>
              <td>
                <table class="row">
                  <tbody>
                    <tr>
                      <th class="columns">
                        <p>Hello from Inky!</p>
                      </th>
                    </tr>
                  </tbody>
                </table>
              </td>
            </tr>
          </tbody>
        </table>
        "#;
        let result = html_to_plain_text(html);
        assert!(result.contains("Hello from Inky!"));
        // Should not contain any HTML table artifacts
        assert!(!result.contains("<table"));
        assert!(!result.contains("<tr"));
        assert!(!result.contains("<td"));
    }

    #[test]
    fn a_data_table_is_a_line_for_each_row() {
        let html = r#"<p>Your order</p>
        <table class="data-table striped">
          <thead><tr><th>Item</th><th>Qty</th><th>Price</th></tr></thead>
          <tbody>
            <tr><td>Widget</td><td>2</td><td>$8.00</td></tr>
            <tr><td>Shipping</td><td></td><td><a href="https://example.com/track">Track</a></td></tr>
          </tbody>
        </table><p>Thanks</p>"#;
        assert_eq!(
            html_to_plain_text(html).trim(),
            "Your order\n\nItem | Qty | Price\nWidget | 2 | $8.00\nShipping | Track (https://example.com/track)\n\nThanks"
        );
    }

    #[test]
    fn a_line_has_no_space_at_its_start_or_end() {
        // The space between two tags of the source is not text.
        let html = "<body>\n  <table><tr><td>\n    <p>  One  </p>\n    <span> Two </span>\n  </td></tr></table>\n</body>";
        assert_eq!(html_to_plain_text(html), "One\n\nTwo\n");
    }

    #[test]
    fn two_cells_are_two_lines() {
        let html = "<table><tr><td>Left</td><td>Right</td></tr></table><div>Below</div>";
        assert_eq!(html_to_plain_text(html), "Left\nRight\nBelow\n");
    }

    #[test]
    fn the_padding_of_a_preheader_is_not_text() {
        let pad = "\u{34f}\u{200c}\u{a0}".repeat(40);
        let html = format!(
            r#"<div class="preheader">Your key is inside.</div><div>{pad}</div><table><tr><td>Hello</td></tr></table>"#
        );
        assert_eq!(html_to_plain_text(&html), "Your key is inside.\n\nHello\n");
    }

    #[test]
    fn a_cell_with_a_space_alone_is_no_line() {
        // A spacer is a cell with `&nbsp;` in it.
        let html = "<p>Above</p><table><tr><td>\u{a0}</td></tr></table><p>Below</p>";
        assert_eq!(html_to_plain_text(html), "Above\n\nBelow\n");
    }

    #[test]
    fn a_space_that_does_not_break_is_a_space() {
        assert_eq!(html_to_plain_text("<p>10\u{a0}km</p>"), "10 km\n");
    }

    #[test]
    fn the_quote_of_inky_is_a_quote() {
        let html = r#"<p>She said:</p><table class="blockquote"><tr><td class="blockquote-inner">Great.<br>Really.</td></tr></table><p>After</p>"#;
        assert_eq!(
            html_to_plain_text(html),
            "She said:\n\n> Great.\n> Really.\n\nAfter\n"
        );
    }

    #[test]
    fn a_button_is_a_line_of_its_own() {
        let html = r#"<table class="blockquote"><tr><td>Quote</td></tr></table>
            <table class="button"><tr><td>
              <table><tr><td><a href="https://example.com/go">Go there</a></td></tr></table>
            </td></tr></table>
            Text after"#;
        assert_eq!(
            html_to_plain_text(html),
            "> Quote\n\nGo there (https://example.com/go)\n\nText after\n"
        );
    }

    #[test]
    fn a_list_at_the_start_keeps_its_indent() {
        assert_eq!(html_to_plain_text("<ul><li>One</li></ul>"), "  * One\n");
    }

    #[test]
    fn test_br_tag() {
        let html = "<p>Line one<br>Line two</p>";
        let result = html_to_plain_text(html);
        assert!(result.contains("Line one\nLine two"));
    }

    #[test]
    fn test_collapse_blank_lines() {
        let input = "a\n\n\n\n\nb";
        let result = collapse_blank_lines(input);
        assert_eq!(result, "a\n\nb\n");
    }

    #[test]
    fn test_pre_preserves_whitespace() {
        let html = "<pre>  indented\n    more indent</pre>";
        let result = html_to_plain_text(html);
        assert!(result.contains("  indented"));
        assert!(result.contains("    more indent"));
    }

    #[test]
    fn test_empty_input() {
        let result = html_to_plain_text("");
        assert!(result.trim().is_empty());
    }

    #[test]
    fn test_head_stripped() {
        let html = "<html><head><title>Test</title></head><body><p>Content</p></body></html>";
        let result = html_to_plain_text(html);
        assert!(!result.contains("Test"));
        assert!(result.contains("Content"));
    }

    #[test]
    fn test_url_not_broken_by_wrap() {
        let html =
            "<p>Visit this link: <a href=\"https://example.com/very/long/path/that/should/not/break\">https://example.com/very/long/path/that/should/not/break</a></p>";
        let result = html_to_plain_text(html);
        // The URL should appear intact on a single line
        assert!(result.contains("https://example.com/very/long/path/that/should/not/break"));
    }
}
