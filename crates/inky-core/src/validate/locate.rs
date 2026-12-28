//! Where a tag is in the template source.
//!
//! The HTML parser does not keep source positions, so the checks that use it
//! name a finding by its place in document order ("the second `<img>`"). This
//! index lists the opening tags of the source in the same order, with their
//! byte ranges, so that a finding can be given a line and column.

use std::ops::Range;

use crate::migrate::scanner::{scan, Token};

/// The longest opening tag quoted in a diagnostic.
const SNIPPET_CHARS: usize = 160;

/// One opening tag in the source.
#[derive(Debug, Clone)]
pub(crate) struct SourceTag {
    /// Lowercase tag name.
    pub name: String,
    /// Lowercase attribute names with their values as written (not decoded).
    pub attrs: Vec<(String, Option<String>)>,
    pub span: Range<usize>,
    /// True when the tag is inside a `<raw>` block.
    pub in_raw: bool,
}

impl SourceTag {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_deref().unwrap_or(""))
    }

    pub fn has_attr(&self, name: &str) -> bool {
        self.attrs.iter().any(|(n, _)| n == name)
    }
}

/// How a parser-based check names the element it found.
#[derive(Debug, Clone)]
pub(crate) struct Anchor {
    pub target: Target,
    /// Position among the matching elements, in document order.
    pub index: usize,
    /// How many elements matched. The position is only used when the source
    /// index finds the same number, so a wrong position is never reported.
    pub total: usize,
    /// True when the check ran on the template without its `<raw>` blocks.
    pub outside_raw: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum Target {
    /// Elements with this tag name.
    Tag(String),
    /// Elements that have this attribute.
    HasAttr(&'static str),
}

pub(crate) struct SourceIndex<'a> {
    src: &'a str,
    pub tags: Vec<SourceTag>,
    line_starts: Vec<usize>,
}

impl<'a> SourceIndex<'a> {
    pub fn new(src: &'a str) -> Self {
        let mut tags = Vec::new();
        collect(src, 0, false, &mut tags);
        let mut line_starts = vec![0];
        line_starts.extend(src.match_indices('\n').map(|(i, _)| i + 1));
        Self {
            src,
            tags,
            line_starts,
        }
    }

    /// 1-based line and column (in characters) of a byte offset.
    pub fn position(&self, offset: usize) -> (u32, u32) {
        let line = self.line_starts.partition_point(|&start| start <= offset) - 1;
        let column = self.src[self.line_starts[line]..offset].chars().count();
        (line as u32 + 1, column as u32 + 1)
    }

    /// The whole template.
    pub fn source(&self) -> &'a str {
        self.src
    }

    /// The source text of an opening tag right after its name.
    pub fn after_name(&self, tag: &SourceTag) -> &'a str {
        self.src
            .get(tag.span.start + 1 + tag.name.len()..tag.span.end)
            .unwrap_or("")
    }

    /// The opening tag as written, shortened when it is very long.
    pub fn snippet(&self, tag: &SourceTag) -> String {
        let text = &self.src[tag.span.clone()];
        if text.chars().count() > SNIPPET_CHARS {
            let cut: String = text.chars().take(SNIPPET_CHARS).collect();
            format!("{}...", cut)
        } else {
            text.to_string()
        }
    }

    /// The source tag an anchor points at, when it can be found reliably.
    pub fn resolve(&self, anchor: &Anchor) -> Option<&SourceTag> {
        let matches: Vec<&SourceTag> = self
            .tags
            .iter()
            .filter(|tag| !(anchor.outside_raw && tag.in_raw))
            .filter(|tag| match &anchor.target {
                Target::Tag(name) => parsed_name(&tag.name) == name,
                Target::HasAttr(attr) => tag.has_attr(attr),
            })
            .collect();
        if matches.len() != anchor.total {
            return None;
        }
        matches.get(anchor.index).copied()
    }
}

/// The name the HTML parser gives a tag: it turns `<image>` into `<img>`.
fn parsed_name(name: &str) -> &str {
    if name == "image" {
        "img"
    } else {
        name
    }
}

/// Collect the opening tags of `src[..]`, which starts at `offset` in the
/// whole template. The scanner leaves a `<raw>` block as text, so its content
/// is scanned again here: raw content reaches the email as written.
fn collect(src: &str, offset: usize, in_raw: bool, tags: &mut Vec<SourceTag>) {
    let doc = scan(src);
    for token in &doc.tokens {
        match token {
            Token::Open(tag) => tags.push(SourceTag {
                name: tag.name.clone(),
                attrs: tag
                    .attrs
                    .iter()
                    .map(|a| (a.name.to_ascii_lowercase(), a.value.clone()))
                    .collect(),
                span: tag.span.start + offset..tag.span.end + offset,
                in_raw,
            }),
            Token::Text(range) => {
                if let Some(inner) = raw_block_content(&src[range.clone()]) {
                    let start = range.start + inner.start;
                    collect(
                        &src[start..range.start + inner.end],
                        offset + start,
                        true,
                        tags,
                    );
                }
            }
            Token::Close(_) => {}
        }
    }
}

/// The byte range of the content of a text run that is one `<raw>` block.
fn raw_block_content(text: &str) -> Option<Range<usize>> {
    let lower = text.to_ascii_lowercase();
    let rest = lower.strip_prefix("<raw")?;
    if !rest.starts_with(|c: char| c == '>' || c.is_ascii_whitespace()) {
        return None;
    }
    let start = lower.find('>')? + 1;
    let end = lower.rfind("</raw")?;
    (start <= end).then_some(start..end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_are_one_based_and_count_characters() {
        let index = SourceIndex::new("a\n  é<b>");
        let tag = &index.tags[0];
        assert_eq!(index.position(tag.span.start), (2, 4));
    }

    #[test]
    fn tags_inside_raw_are_listed_and_marked() {
        let index = SourceIndex::new("<p><raw><img src=x></raw><img src=y>");
        let names: Vec<_> = index
            .tags
            .iter()
            .map(|t| (t.name.as_str(), t.in_raw))
            .collect();
        assert_eq!(names, vec![("p", false), ("img", true), ("img", false)]);
    }

    #[test]
    fn a_count_mismatch_gives_no_position() {
        let index = SourceIndex::new("<img><img>");
        let anchor = Anchor {
            target: Target::Tag("img".into()),
            index: 0,
            total: 3,
            outside_raw: false,
        };
        assert!(index.resolve(&anchor).is_none());
    }
}
