//! The CSS of a built email, as text: which rules the email can use, and
//! the `<style>` blocks that inlining leaves behind.

use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The class names that the HTML uses.
pub(crate) fn classes_in(html: &str) -> HashSet<String> {
    static RE_CLASS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?i)\bclass\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
    RE_CLASS
        .captures_iter(html)
        .filter_map(|found| found.get(1).or_else(|| found.get(2)))
        .flat_map(|value| value.as_str().split_whitespace())
        .map(str::to_string)
        .collect()
}

/// The stylesheet without the rules that cannot apply: a selector that
/// names a class which is not in `used` matches nothing. A rule keeps the
/// selectors that can match, and goes when none can; a `@media` block goes
/// when it has no rule left.
///
/// A selector without a class always stays, and so does one whose classes
/// are inside `:not()` or another function, or belong to a mail client.
pub(crate) fn trim(css: &str, used: &HashSet<String>) -> String {
    let mut out = String::with_capacity(css.len());
    let mut start = 0;
    let mut marks = code(css).into_iter();
    let mut round = 0usize;
    while let Some((at, c)) = marks.next() {
        match c {
            '(' => round += 1,
            ')' => round = round.saturating_sub(1),
            // A statement without a block: `@charset`, `@import`
            ';' if round == 0 => {
                out.push_str(&css[start..=at]);
                start = at + 1;
            }
            '{' if round == 0 => {
                let mut depth = 1usize;
                let mut close = css.len();
                for (inner, c) in marks.by_ref() {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        close = inner;
                        break;
                    }
                }
                push_rule(&mut out, &css[start..at], &css[at + 1..close], used);
                start = (close + 1).min(css.len());
            }
            _ => {}
        }
    }
    out.push_str(&css[start..]);
    out
}

/// The at-rules that hold style rules.
const GROUPS: &[&str] = &["@media", "@supports", "@layer", "@container", "@document"];

/// Write one rule, or what is left of it.
fn push_rule(out: &mut String, prelude: &str, body: &str, used: &HashSet<String>) {
    let name = prelude.trim_start();
    let space = &prelude[..prelude.len() - name.len()];
    if name.starts_with('@') {
        let lower = name.to_ascii_lowercase();
        if !GROUPS.iter().any(|group| lower.starts_with(group)) {
            // `@font-face`, `@keyframes`: nothing in it names a class
            out.push_str(&format!("{prelude}{{{body}}}"));
            return;
        }
        let rules = trim(body, used);
        if !rules.trim().is_empty() {
            out.push_str(&format!("{prelude}{{{rules}}}"));
        }
        return;
    }
    let all = selectors(name);
    let kept: Vec<&str> = all
        .iter()
        .copied()
        .filter(|selector| can_match(selector, used))
        .collect();
    if kept.len() == all.len() {
        out.push_str(&format!("{prelude}{{{body}}}"));
    } else if !kept.is_empty() {
        let list: Vec<&str> = kept.iter().map(|selector| selector.trim()).collect();
        out.push_str(&format!("{space}{}{{{body}}}", list.join(",")));
    }
}

/// The selectors of a selector list.
fn selectors(list: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    for (at, c) in code(list) {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                found.push(&list[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    found.push(&list[start..]);
    found
}

/// False when the selector names a class that the email does not use.
fn can_match(selector: &str, used: &HashSet<String>) -> bool {
    let mut depth = 0usize;
    let mut quote = None;
    let mut chars = selector.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(open) = quote {
            match c {
                '\\' => {
                    chars.next();
                }
                c if c == open => quote = None,
                _ => {}
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '\\' => {
                chars.next();
            }
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            '.' if depth == 0 => {
                let mut class = String::new();
                while let Some(&next) = chars.peek() {
                    if next == '\\' {
                        chars.next();
                        class.extend(chars.next());
                    } else if next.is_alphanumeric() || next == '-' || next == '_' {
                        class.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if !used.contains(&class) && !from_a_mail_client(&class) {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

/// A class that a mail client puts on the email, so it is never in the
/// HTML of the build.
fn from_a_mail_client(class: &str) -> bool {
    const NAMES: &[&str] = &["ExternalClass", "ReadMsgBody", "yshortcuts"];
    const PREFIXES: &[&str] = &["Mso", "moz-", "gmail_", "apple-"];
    NAMES.contains(&class) || PREFIXES.iter().any(|prefix| class.starts_with(prefix))
}

/// The attribute that marks a tag of the author's own in the source, for
/// as long as the build runs. It is not in the output.
const OWN: &str = "data-inky-own";

/// The tags that the framework styles by name, and that an author also
/// writes. `<center>` is not one: that tag is an Inky component.
const STYLED_TAGS: &[&str] = &["table", "thead", "tbody", "tfoot", "tr", "td", "th", "img"];

/// Mark the tables, rows, cells and images of the template: the ones the
/// author wrote, as opposed to the ones a component will write.
pub(crate) fn mark_own_markup(html: &str) -> String {
    static RE_TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"(?i)<({})([\s/>])", STYLED_TAGS.join("|"))).unwrap()
    });
    RE_TAG
        .replace_all(html, |tag: &regex::Captures| {
            format!("<{} {OWN}{}", &tag[1], &tag[2])
        })
        .into_owned()
}

/// Take the marks of [`mark_own_markup`] away again, from the tags and
/// from any rule of [`for_generated_markup`] that is still in the HTML.
pub(crate) fn unmark_own_markup(html: &str) -> String {
    static RE_MARK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r#":where\(:not\(\[{OWN}\]\)\)| {OWN}(?:="")?"#)).unwrap()
    });
    RE_MARK.replace_all(html, "").into_owned()
}

/// The stylesheet with every rule for a bare tag kept away from the markup
/// of the author: `td` and `th.column table` become rules for the cells and
/// tables without the mark of [`mark_own_markup`]. `:where()` adds nothing
/// to the weight of a selector, so the order of the rules stays as it is.
/// Rules inside `@media` are left alone: they are not inlined.
pub(crate) fn for_generated_markup(css: &str) -> String {
    let mut out = String::with_capacity(css.len() + css.len() / 8);
    let mut start = 0;
    let mut marks = code(css).into_iter();
    while let Some((at, c)) = marks.next() {
        match c {
            ';' => {
                out.push_str(&css[start..=at]);
                start = at + 1;
            }
            '{' => {
                let mut depth = 1usize;
                let mut close = css.len();
                for (inner, c) in marks.by_ref() {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        close = inner;
                        break;
                    }
                }
                let prelude = &css[start..at];
                if prelude.trim_start().starts_with('@') {
                    out.push_str(prelude);
                } else {
                    let scoped: Vec<String> =
                        selectors(prelude).into_iter().map(not_own_markup).collect();
                    out.push_str(&scoped.join(","));
                }
                out.push_str(&css[at..(close + 1).min(css.len())]);
                start = (close + 1).min(css.len());
            }
            _ => {}
        }
    }
    out.push_str(&css[start..]);
    out
}

/// One selector, kept away from the author's markup when the element it
/// selects is named by its tag alone.
fn not_own_markup(selector: &str) -> String {
    // The last compound selector: what follows the last combinator.
    let mut subject = 0;
    let mut depth = 0usize;
    for (at, c) in code(selector.trim_end()) {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ' ' | '>' | '+' | '~' if depth == 0 => subject = at + 1,
            _ => {}
        }
    }
    let compound = selector[subject..].trim_end();
    let tag_end = compound
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(compound.len());
    let (tag, rest) = compound.split_at(tag_end);
    let by_tag_alone =
        STYLED_TAGS.contains(&tag.to_ascii_lowercase().as_str()) && !rest.contains(['.', '#', '[']);
    if !by_tag_alone {
        return selector.to_string();
    }
    format!(
        "{}{tag}:where(:not([{OWN}])){rest}{}",
        &selector[..subject],
        &selector[subject + compound.len()..]
    )
}

/// The characters of `css` that are code: not in a string, not in a
/// comment and not escaped.
fn code(css: &str) -> Vec<(usize, char)> {
    let mut found = Vec::new();
    let mut chars = css.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' | '\'' => {
                while let Some((_, next)) = chars.next() {
                    if next == '\\' {
                        chars.next();
                    } else if next == c {
                        break;
                    }
                }
            }
            '/' if matches!(chars.peek(), Some((_, '*'))) => {
                chars.next();
                let mut star = false;
                for (_, next) in chars.by_ref() {
                    if star && next == '/' {
                        break;
                    }
                    star = next == '*';
                }
            }
            '\\' => {
                chars.next();
            }
            _ => found.push((at, c)),
        }
    }
    found
}

/// Take the `<style>` blocks out of the HTML: the HTML without them, and
/// their CSS. A block inside a conditional comment is for one client and
/// stays. The rules of a block with a `media` attribute go inside `@media`.
pub(crate) fn take_style_blocks(html: &str) -> (String, String) {
    static RE_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?si)<!--\[if[^\]]*\]>.*?<!\[endif\]-->|<style([^>]*)>(.*?)</style>\n?")
            .unwrap()
    });
    static RE_MEDIA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?i)\bmedia\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

    let mut sheets: Vec<String> = Vec::new();
    let without = RE_BLOCK.replace_all(html, |found: &regex::Captures| {
        let Some(css) = found.get(2) else {
            return found[0].to_string();
        };
        let css = css.as_str().trim();
        let media = RE_MEDIA
            .captures(&found[1])
            .and_then(|media| media.get(1).or_else(|| media.get(2)))
            .map(|media| media.as_str().trim())
            .filter(|media| !media.is_empty() && !media.eq_ignore_ascii_case("all"));
        if !css.is_empty() {
            sheets.push(match media {
                Some(media) => format!("@media {media}{{{css}}}"),
                None => css.to_string(),
            });
        }
        String::new()
    });
    (without.into_owned(), sheets.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn used(classes: &[&str]) -> HashSet<String> {
        classes.iter().map(|class| class.to_string()).collect()
    }

    #[test]
    fn the_classes_of_the_html_are_found() {
        let html = r#"<table class="row  collapse"><td CLASS='small-6 first'></td></table>"#;
        assert_eq!(
            classes_in(html),
            used(&["row", "collapse", "small-6", "first"])
        );
    }

    #[test]
    fn the_tables_and_images_of_the_template_are_marked() {
        let html = r#"<table class="x"><thead><tr><th>a</th><td>b</td></tr></thead></table><img src="a.png"/><img><p>x</p><title>t</title><track>"#;
        assert_eq!(
            mark_own_markup(html),
            r#"<table data-inky-own class="x"><thead data-inky-own><tr data-inky-own><th data-inky-own>a</th><td data-inky-own>b</td></tr></thead></table><img data-inky-own src="a.png"/><img data-inky-own><p>x</p><title>t</title><track>"#
        );
    }

    #[test]
    fn the_marks_are_taken_away_again() {
        let html = r#"<table data-inky-own="" class="x"><td data-inky-own>b</td></table><style>td:where(:not([data-inky-own])):hover{color:red}</style>"#;
        assert_eq!(
            unmark_own_markup(html),
            r#"<table class="x"><td>b</td></table><style>td:hover{color:red}</style>"#
        );
    }

    #[test]
    fn a_rule_for_a_bare_tag_is_kept_away_from_the_author_s_markup() {
        let css = "table,td.x, th.column table,a img{margin:0}table.button:hover table td{color:red}p,center,.x th.y{margin:0}";
        assert_eq!(
            for_generated_markup(css),
            "table:where(:not([data-inky-own])),td.x, th.column table:where(:not([data-inky-own])),a img:where(:not([data-inky-own])){margin:0}table.button:hover table td:where(:not([data-inky-own])){color:red}p,center,.x th.y{margin:0}"
        );
    }

    #[test]
    fn a_pseudo_class_stays_behind_the_scope_and_media_rules_stay_as_they_are() {
        let css =
            "tr>td:first-child{margin:0}@media print{td{margin:0}}@import url(a.css);img{border:0}";
        assert_eq!(
            for_generated_markup(css),
            "tr>td:where(:not([data-inky-own])):first-child{margin:0}@media print{td{margin:0}}@import url(a.css);img:where(:not([data-inky-own])){border:0}"
        );
    }

    #[test]
    fn a_rule_for_a_class_that_is_not_used_goes() {
        let css = ".a{color:red}.b{color:blue}p{margin:0}";
        assert_eq!(trim(css, &used(&["a"])), ".a{color:red}p{margin:0}");
    }

    #[test]
    fn a_rule_keeps_the_selectors_that_can_match() {
        let css = "td.a, td.b ,th.a.b,h1{color:red}";
        assert_eq!(trim(css, &used(&["a"])), "td.a,h1{color:red}");
        assert_eq!(trim(css, &used(&["a", "b"])), css);
    }

    #[test]
    fn a_media_block_goes_when_no_rule_is_left() {
        let css =
            "@media (max-width:596px){.b{width:100%}}@media print{.a{color:#000}.b{color:#111}}";
        assert_eq!(trim(css, &used(&["a"])), "@media print{.a{color:#000}}");
    }

    #[test]
    fn a_class_inside_a_function_or_an_attribute_keeps_the_selector() {
        let css = r#"a:not(.b){color:red}[class~="x.y"]{color:blue}td:is(.b,.c){margin:0}"#;
        assert_eq!(trim(css, &used(&[])), css);
    }

    #[test]
    fn a_class_of_a_mail_client_stays() {
        let css =
            ".ExternalClass,.ReadMsgBody{width:100%}.MsoNormal{margin:0}.gmail_quote{color:red}";
        assert_eq!(trim(css, &used(&[])), css);
    }

    #[test]
    fn other_at_rules_and_statements_stay() {
        let css = "@charset \"UTF-8\";@import url(a.css);@font-face{font-family:X;src:url(x.woff)}@keyframes spin{50.5%{top:0}}.b{color:red}";
        assert_eq!(
            trim(css, &used(&[])),
            "@charset \"UTF-8\";@import url(a.css);@font-face{font-family:X;src:url(x.woff)}@keyframes spin{50.5%{top:0}}"
        );
    }

    #[test]
    fn a_brace_in_a_string_or_a_comment_is_not_the_end_of_a_rule() {
        let css = ".a::before{content:\"}\"}/* .b{ */.b{color:red}.a{color:blue}";
        assert_eq!(
            trim(css, &used(&["a"])),
            ".a::before{content:\"}\"}.a{color:blue}"
        );
    }

    #[test]
    fn an_escaped_character_is_part_of_the_class() {
        let css = r".small-1\/2{width:50%}.b\:c{color:red}";
        assert_eq!(trim(css, &used(&["small-1/2"])), r".small-1\/2{width:50%}");
    }

    #[test]
    fn a_stylesheet_that_ends_in_the_middle_of_a_rule_is_kept_to_its_end() {
        assert_eq!(trim(".a{color:red", &used(&["a"])), ".a{color:red}");
        assert_eq!(trim("p{margin:0}  ", &used(&[])), "p{margin:0}  ");
    }
}
