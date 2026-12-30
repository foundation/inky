//! The variables that the SCSS of a template sets.
//!
//! A template sets a variable of the stylesheet with `$name: value;` in a
//! `<style type="text/scss">` block or in a linked SCSS file. A misspelled
//! name is a new variable that nothing reads, so it changes nothing. This
//! module finds such a name, so that the build can say so.

use std::collections::HashSet;

/// One warning for each variable that the SCSS sets at its top level, that
/// the stylesheet does not have, and that the SCSS does not read.
///
/// A variable that the author defines and uses in their own Sass is fine.
pub(crate) fn unknown_variable_warnings(user_scss: &str) -> Vec<String> {
    let names = Names::of(user_scss);
    names
        .set
        .iter()
        .filter(|written| !names.read.contains(&sass_name(written)))
        .filter_map(|written| {
            let reason = crate::scss::variable(&sass_name(written)).err()?;
            Some(format!(
                "The SCSS of the template sets ${written} and does not read it. {reason}"
            ))
        })
        .collect()
}

/// Sass reads `$primary_color` and `$primary-color` as one variable.
fn sass_name(written: &str) -> String {
    written.replace('_', "-")
}

/// The variables of some SCSS.
#[derive(Default)]
struct Names<'a> {
    /// Each variable that is set at the top level, once, as it is written.
    set: Vec<&'a str>,
    /// Each variable that is read, by its Sass name.
    read: HashSet<String>,
}

impl<'a> Names<'a> {
    /// Read the SCSS without a Sass parser, so it errs on the side of a
    /// read: a name that is in a string, in brackets or inside a block is
    /// never an assignment. An argument with a name (`rgba($color: red)`)
    /// and a variable of a function are therefore not judged.
    fn of(scss: &'a str) -> Self {
        let bytes = scss.as_bytes();
        let mut names = Self::default();
        let mut seen = HashSet::new();
        let (mut blocks, mut brackets) = (0usize, 0usize);
        let mut at = 0;
        while at < bytes.len() {
            match bytes[at] {
                quote @ (b'"' | b'\'') => {
                    at += 1;
                    while at < bytes.len() && bytes[at] != quote {
                        match bytes[at] {
                            b'\\' => at += 2,
                            // Interpolation: "#{$name}".
                            b'$' => {
                                let end = name_end(bytes, at + 1);
                                names.read.insert(sass_name(&scss[at + 1..end]));
                                at = end;
                            }
                            _ => at += 1,
                        }
                    }
                    at += 1;
                }
                b'/' if bytes.get(at + 1) == Some(&b'*') => {
                    at = scss[at + 2..]
                        .find("*/")
                        .map_or(bytes.len(), |end| at + end + 4);
                }
                // The two slashes of `http://` are not a comment.
                b'/' if bytes.get(at + 1) == Some(&b'/') && (at == 0 || bytes[at - 1] != b':') => {
                    at = scss[at..].find('\n').map_or(bytes.len(), |end| at + end);
                }
                b'$' => {
                    let end = name_end(bytes, at + 1);
                    let name = &scss[at + 1..end];
                    let after = scss[end..].trim_start().as_bytes().first();
                    if blocks == 0 && brackets == 0 && after == Some(&b':') {
                        if seen.insert(sass_name(name)) {
                            names.set.push(name);
                        }
                    } else if !name.is_empty() {
                        names.read.insert(sass_name(name));
                    }
                    at = end;
                }
                other => {
                    match other {
                        b'{' => blocks += 1,
                        b'}' => blocks = blocks.saturating_sub(1),
                        b'(' => brackets += 1,
                        b')' => brackets = brackets.saturating_sub(1),
                        // No bracket is open across a semicolon, so one
                        // that is not closed does not hide what follows.
                        b';' => brackets = 0,
                        _ => {}
                    }
                    at += 1;
                }
            }
        }
        names
    }
}

/// Where the name that starts at `start` ends.
fn name_end(bytes: &[u8], start: usize) -> usize {
    let is_name =
        |byte: &u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_') || !byte.is_ascii();
    start
        + bytes[start..]
            .iter()
            .take_while(|byte| is_name(byte))
            .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(scss: &str) -> Vec<String> {
        unknown_variable_warnings(scss)
            .iter()
            .map(|warning| {
                let rest = warning.split_once("sets $").expect(warning).1;
                rest.split_once(' ').unwrap().0.to_string()
            })
            .collect()
    }

    #[test]
    fn a_misspelled_variable_is_a_warning_with_the_nearest_name() {
        assert_eq!(
            unknown_variable_warnings("$buton-radius: 9px;"),
            [
                "The SCSS of the template sets $buton-radius and does not read it. \
              The stylesheet has no variable 'buton-radius'. Did you mean 'button-radius'? \
              For the list, run `inky variables` or call variables()"
            ]
        );
    }

    #[test]
    fn a_variable_of_the_stylesheet_is_fine() {
        assert_eq!(
            names("$primary-color: #123456;\n$button-radius: 9px;"),
            [""; 0]
        );
    }

    #[test]
    fn an_underscore_is_a_hyphen_in_a_sass_name() {
        assert_eq!(names("$primary_color: #123456;"), [""; 0]);
        assert_eq!(
            names("$brand_color: red;\na { color: $brand-color; }"),
            [""; 0]
        );
    }

    #[test]
    fn a_variable_that_the_author_defines_and_reads_is_fine() {
        assert_eq!(names("$brand: #123456;\n$primary-color: $brand;"), [""; 0]);
        assert_eq!(
            names("$side: left;\ntd { padding-#{$side}: 4px; }"),
            [""; 0]
        );
    }

    #[test]
    fn a_variable_that_is_read_inside_a_string_is_fine() {
        assert_eq!(
            names("$face: Georgia;\na { font-family: \"#{$face}, serif\"; }"),
            [""; 0]
        );
    }

    #[test]
    fn a_variable_that_the_author_defines_and_does_not_read_is_a_warning() {
        let warnings = unknown_variable_warnings("$zzzzzzzzzz: 1px;");
        assert_eq!(warnings.len(), 1);
        assert!(!warnings[0].contains("Did you mean"), "{}", warnings[0]);
    }

    #[test]
    fn a_variable_is_named_once() {
        assert_eq!(
            names("$buton-radius: 9px;\n$buton-radius: 10px;\n$primry-color: red;"),
            ["buton-radius", "primry-color"]
        );
    }

    #[test]
    fn an_assignment_in_a_comment_or_a_string_is_not_read() {
        assert_eq!(names("// $buton-radius: 9px;"), [""; 0]);
        assert_eq!(names("/* $buton-radius: 9px;\n */"), [""; 0]);
        assert_eq!(names("a { content: \"$buton-radius: 9px;\"; }"), [""; 0]);
    }

    #[test]
    fn a_read_in_a_comment_does_not_count() {
        assert_eq!(
            names("$buton-radius: 9px; // $buton-radius is the corner\n"),
            ["buton-radius"]
        );
    }

    #[test]
    fn an_argument_with_a_name_is_not_an_assignment() {
        assert_eq!(
            names("a { color: rgba($color: #123456, $alpha: 0.5); }"),
            [""; 0]
        );
        assert_eq!(
            names("$tint: rgba($color: #123456, $alpha: 0.5);\na { color: $tint; }"),
            [""; 0]
        );
        assert_eq!(names("@mixin pad($size: 4px) { padding: $size; }"), [""; 0]);
    }

    #[test]
    fn a_variable_inside_a_block_is_not_judged() {
        assert_eq!(
            names("@function twice($n) { $unused: $n * 2; @return $n; }"),
            [""; 0]
        );
        assert_eq!(names("a { $local: 1px; }"), [""; 0]);
    }

    #[test]
    fn two_slashes_in_an_address_are_not_a_comment() {
        assert_eq!(
            names("a { background: url(http://example.com/a.png); } $buton-radius: 9px;"),
            ["buton-radius"]
        );
    }

    #[test]
    fn a_bracket_that_is_not_closed_ends_at_the_semicolon() {
        assert_eq!(
            names("$broken: (1;\n$buton-radius: 9px;"),
            ["broken", "buton-radius"]
        );
    }

    #[test]
    fn a_default_or_a_global_flag_changes_nothing() {
        assert_eq!(names("$buton-radius: 9px !default;"), ["buton-radius"]);
    }
}
