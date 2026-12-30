//! The Sass that an author wrote for a build, and where each piece of it
//! is from.
//!
//! The compiler gets one entry file: the linked `.scss` files, then the
//! `<style type="text/scss">` blocks. An author knows the third line of a
//! block, not the line of that file, so each piece keeps its place.

/// Closes a piece of Sass, so that more Sass can follow it.
///
/// Sass allows the last declaration of a file to have no semicolon. A block
/// or a linked file is written as a file of its own, but it is one piece of
/// the entry file here. A `;` on its own is valid Sass, and it is on the
/// line of what follows, so the line numbers of a piece stay as they are.
pub(super) const SASS_SEPARATOR: &str = ";";

/// The Sass of an author, in the order it is compiled.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuthorSass {
    source: String,
    pieces: Vec<Piece>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Piece {
    origin: Origin,
    /// The line of the source that the piece starts on, counted from 1.
    first_line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Origin {
    /// Sass that was given as text, not read from a template.
    Given,
    /// A linked file, by the `href` of its link.
    File(String),
    /// A `<style type="text/scss">` block.
    Block,
}

/// One line of the Sass, as its author knows it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Place<'a> {
    /// The line in its block or file, counted from 1.
    pub line: usize,
    /// The block or the file: "the SCSS block", "SCSS block 2", "theme.scss".
    pub of: String,
    /// The line as the author wrote it.
    pub text: &'a str,
    /// How many columns later the line starts in the source.
    pub shift: usize,
}

impl AuthorSass {
    /// Sass that is one text.
    pub fn given(sass: &str) -> Self {
        let mut given = Self::default();
        if !sass.is_empty() {
            given.push(Origin::Given, sass);
        }
        given
    }

    pub(super) fn push_file(&mut self, href: &str, sass: &str) {
        self.push(Origin::File(href.to_string()), sass);
    }

    pub(super) fn push_block(&mut self, sass: &str) {
        self.push(Origin::Block, sass);
    }

    fn push(&mut self, origin: Origin, sass: &str) {
        let first_line = self.line_count() + 1;
        if !self.source.is_empty() {
            self.source.push_str(SASS_SEPARATOR);
        }
        self.source.push_str(sass);
        if !sass.ends_with('\n') {
            self.source.push('\n');
        }
        self.pieces.push(Piece { origin, first_line });
    }

    /// The pieces as one text. Each piece ends its last line.
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn into_source(self) -> String {
        self.source
    }

    pub(super) fn line_count(&self) -> usize {
        self.source.matches('\n').count()
    }

    /// The place of a line of the source, counted from 1.
    pub(super) fn place(&self, line: usize) -> Option<Place<'_>> {
        if line == 0 || line > self.line_count() {
            return None;
        }
        let index = self.pieces.iter().rposition(|p| p.first_line <= line)?;
        let piece = &self.pieces[index];
        let line_in_piece = line - piece.first_line + 1;
        // Only the first line of a later piece has the separator before it.
        let shift = if index > 0 && line_in_piece == 1 {
            SASS_SEPARATOR.len()
        } else {
            0
        };
        Some(Place {
            line: line_in_piece,
            of: self.name_of(index),
            text: &self.source.lines().nth(line - 1)?[shift..],
            shift,
        })
    }

    fn name_of(&self, index: usize) -> String {
        let is_block = |piece: &Piece| piece.origin == Origin::Block;
        match &self.pieces[index].origin {
            Origin::Given => "the SCSS".to_string(),
            Origin::File(href) => href.clone(),
            Origin::Block if self.pieces.iter().filter(|p| is_block(p)).count() == 1 => {
                "the SCSS block".to_string()
            }
            Origin::Block => {
                let number = self.pieces[..=index].iter().filter(|p| is_block(p)).count();
                format!("SCSS block {number}")
            }
        }
    }

    /// Where each piece starts and what it is. Two sources with the same
    /// text and the same layout give the same messages.
    pub(super) fn layout(&self) -> String {
        format!("{:?}", self.pieces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(sass: &AuthorSass, line: usize) -> (usize, String, String, usize) {
        let place = sass.place(line).expect("no place");
        (place.line, place.of, place.text.to_string(), place.shift)
    }

    #[test]
    fn a_line_of_the_one_block_is_named_by_its_line() {
        let mut sass = AuthorSass::default();
        sass.push_block("\n$a: 1;\n$b: 2;\n");
        assert_eq!(
            place(&sass, 3),
            (3, "the SCSS block".to_string(), "$b: 2;".to_string(), 0)
        );
    }

    #[test]
    fn a_line_of_a_later_piece_counts_from_the_start_of_that_piece() {
        let mut sass = AuthorSass::default();
        sass.push_file("theme.scss", "$a: 1;\n$b: 2;");
        sass.push_block("$c: 3;\n$d: 4;\n");
        sass.push_block("$e: 5;");
        assert_eq!(sass.source(), "$a: 1;\n$b: 2;\n;$c: 3;\n$d: 4;\n;$e: 5;\n");
        assert_eq!(
            place(&sass, 2),
            (2, "theme.scss".to_string(), "$b: 2;".to_string(), 0)
        );
        // The separator before a piece is not a column of its first line.
        assert_eq!(
            place(&sass, 3),
            (1, "SCSS block 1".to_string(), "$c: 3;".to_string(), 1)
        );
        assert_eq!(
            place(&sass, 4),
            (2, "SCSS block 1".to_string(), "$d: 4;".to_string(), 0)
        );
        assert_eq!(
            place(&sass, 5),
            (1, "SCSS block 2".to_string(), "$e: 5;".to_string(), 1)
        );
    }

    #[test]
    fn a_line_after_the_last_piece_has_no_place() {
        let sass = AuthorSass::given("$a: 1;\n$b: 2;");
        assert_eq!(
            place(&sass, 2),
            (2, "the SCSS".to_string(), "$b: 2;".to_string(), 0)
        );
        assert_eq!(sass.place(3), None);
        assert_eq!(sass.place(0), None);
        assert_eq!(AuthorSass::given("").place(1), None);
    }
}
