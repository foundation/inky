use std::sync::LazyLock;

use regex::Regex;

use super::El;

static RE_TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->|<[^>]*>").unwrap());
static RE_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

/// Every way a client hides text: each one is honored by some clients and
/// ignored by others, so the preheader carries all of them.
const HIDDEN: &str = "display: none; font-size: 1px; line-height: 1px; max-height: 0; max-width: 0; opacity: 0; overflow: hidden; color: transparent; mso-hide: all;";

/// One unit of padding. A client collapses plain spaces, so the padding
/// mixes characters that have no width with a space that does not break.
const PAD: &str = "&#847;&zwnj;&nbsp;";

/// The inbox shows about this many characters of preview; a shorter text is
/// padded up to it so that body content does not follow it in the preview.
const PREVIEW_LENGTH: usize = 150;

/// The least padding, for a text that is already long.
const MIN_PADDING: usize = 20;

/// `<preheader>Your preheader text here</preheader>`
///
/// `<preview>` is another name for the same tag.
///
/// The normal path is [`take_previews`] + [`preheader`], which also move the
/// text to the start of the body. This renders a `<preview>` that path did
/// not take (one without a closing tag), in place.
pub fn make_preview(el: &El) -> String {
    preheader(el.inner())
}

/// Parts of a document where a tag is text, not markup.
static RE_NOT_MARKUP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<!--.*?-->|<script[\s>].*?</script\s*>|<style[\s>].*?</style\s*>").unwrap()
});
static RE_RAW_PLACEHOLDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--(###raw\d+###)-->").unwrap());
static RE_BARE_RAW_PLACEHOLDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"###raw\d+###").unwrap());

/// The matches of `re` that are markup: not inside a comment, a script or
/// a style block. A `<raw>` placeholder is a comment, but it never holds
/// the tags looked for here.
fn markup_matches(re: &Regex, html: &str) -> Vec<(std::ops::Range<usize>, Option<String>)> {
    let skipped: Vec<std::ops::Range<usize>> =
        RE_NOT_MARKUP.find_iter(html).map(|m| m.range()).collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at <= html.len() {
        let Some(caps) = re.captures_at(html, at) else {
            break;
        };
        let whole = caps.get(0).unwrap();
        // The tag itself starts after the line break the match may include.
        let tag_start = whole.start() + whole.as_str().find('<').unwrap_or(0);
        if let Some(skip) = skipped.iter().find(|range| range.contains(&tag_start)) {
            at = skip.end;
            continue;
        }
        found.push((whole.range(), caps.get(1).map(|m| m.as_str().to_string())));
        at = whole.end();
    }
    found
}

/// The pattern that finds a preheader tag. `names` are the names the tag
/// goes by (`preheader`, `preview`), as a regex alternation.
pub fn pattern(names: &str) -> Regex {
    Regex::new(&format!(
        r"(?is)(?:\n[ \t]*)?<(?:{names})(?:\s[^>]*)?/>|(?:\n[ \t]*)?<(?:{names})(?:\s[^>]*)?>(.*?)</(?:{names})\s*>"
    ))
    .unwrap()
}

/// Remove every preheader tag from the source and return the content of
/// the first one that has text. Later ones are dropped: an inbox shows one
/// preview line. `re` is the [`pattern`] of the tag. A tag inside a comment,
/// a script or a style block is left where it is.
pub fn take_previews(html: &str, re: &Regex) -> (Option<String>, String) {
    let found = markup_matches(re, html);
    if found.is_empty() {
        return (None, html.to_string());
    }
    let mut first = None;
    let mut rest = String::with_capacity(html.len());
    let mut at = 0;
    for (range, content) in found {
        rest.push_str(&html[at..range.start]);
        at = range.end;
        let content = content.unwrap_or_default();
        if first.is_none() && !content.trim().is_empty() {
            first = Some(content);
        }
    }
    rest.push_str(&html[at..]);
    (Some(first.unwrap_or_default()), rest)
}

/// The hidden preheader block for a preview text, or nothing when the text
/// is empty. Markup is removed: the inbox preview is plain text, and a link
/// or image in a hidden block is what spam filters look for. The content of
/// a `<raw>` block stays: it is written as its author wrote it.
pub fn preheader(content: &str) -> String {
    let text = RE_RAW_PLACEHOLDER.replace_all(content, "$1");
    let text = RE_TAGS.replace_all(&text, "");
    let text = RE_SPACE.replace_all(text.trim(), " ");
    let text = text.replace('<', "&lt;").replace('>', "&gt;");
    let text = RE_BARE_RAW_PLACEHOLDER.replace_all(&text, "<!--$0-->");
    if text.is_empty() {
        return String::new();
    }
    let padding = PREVIEW_LENGTH
        .saturating_sub(text.chars().count())
        .max(MIN_PADDING);
    format!(
        r#"<div class="preheader" style="{HIDDEN}">{text}</div><div style="{HIDDEN}">{}</div>"#,
        PAD.repeat(padding)
    )
}

/// Put the preheader first in the body: an inbox builds its preview from the
/// first text of the email. A fragment has no body, so it goes first. A
/// `<body` in a comment (a note, or the Outlook-only half of a conditional
/// body tag) is not the body.
pub fn place_preheader(html: &str, preheader: &str) -> String {
    static RE_BODY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)<body(?:\s[^>]*)?>").unwrap());
    if preheader.is_empty() {
        return html.to_string();
    }
    let at = markup_matches(&RE_BODY, html)
        .first()
        .map_or(0, |(range, _)| range.end);
    format!("{}{}{}", &html[..at], preheader, &html[at..])
}
