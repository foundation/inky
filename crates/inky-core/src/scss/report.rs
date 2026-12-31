//! What the Sass compiler says, in the words of the author.
//!
//! The compiler reads an entry file that Inky writes: the variables of the
//! build, the Sass of the author, then the import of the framework. Its
//! errors and the `@warn` and `@debug` of the Sass name a line of that
//! file. An author never sees the file, so a line is named here by what it
//! is: a line of a block, a linked file, a variable or a file of Inky.

use std::cell::RefCell;

use codemap::SpanLoc;

use super::author::{AuthorSass, Place};
use super::{EMBEDDED_ROOT, ENTRY_FILENAME};

/// The entry file of one compile.
#[derive(Debug)]
pub(super) struct Entry<'a> {
    /// One line each, before the Sass of the author.
    pub variables: &'a [(String, String)],
    pub sass: &'a AuthorSass,
}

enum Location<'a> {
    Variable(&'a str),
    Author(Place<'a>),
    /// After the Sass of the author: Inky's own last lines of the entry.
    End,
    /// A file of the framework, with a line counted from 1.
    Framework(String, usize),
}

impl Entry<'_> {
    fn locate(&self, at: &SpanLoc) -> Location<'_> {
        let file = at.file.name();
        let line = at.begin.line + 1;
        if !file.ends_with(ENTRY_FILENAME) {
            return Location::Framework(framework_file(file), line);
        }
        if let Some((name, _)) = self.variables.get(line - 1) {
            return Location::Variable(name);
        }
        match self.sass.place(line - self.variables.len()) {
            Some(place) => Location::Author(place),
            None => Location::End,
        }
    }

    /// The text of a compile error.
    pub fn error(&self, error: &grass::Error) -> String {
        let as_the_compiler_shows_it = || {
            let shown = error.to_string();
            shown.trim_end().trim_start_matches("Error: ").to_string()
        };
        let grass::ErrorKind::ParseError { message, loc, .. } = error.clone().kind() else {
            return as_the_compiler_shows_it();
        };
        match self.locate(&loc) {
            Location::Author(place) => excerpt(&message, &place, &loc),
            Location::Variable(name) => {
                format!("{message}\n  in the value of the variable '{name}'")
            }
            Location::End => format!(
                "{message}\n  at the end of the SCSS. Is a block, a bracket or a string not closed?"
            ),
            Location::Framework(file, _) => {
                let shown = as_the_compiler_shows_it()
                    .replace(&format!("./{}", loc.file.name()), &format!("inky/{file}"));
                format!(
                    "{shown}\n  This line is in the stylesheet of Inky, \
                     so the cause is most likely the value of a variable."
                )
            }
        }
    }

    /// The text of a `@warn` or a `@debug`.
    fn note(&self, rule: &str, at: &SpanLoc, message: &str) -> String {
        let place = match self.locate(at) {
            Location::Author(place) => format!("line {} of {}", place.line, place.of),
            Location::Variable(name) => format!("the variable '{name}'"),
            Location::End => "the SCSS".to_string(),
            Location::Framework(file, line) => format!("line {line} of inky/{file}"),
        };
        format!("Sass {rule} in {place}: {message}")
    }
}

/// The name of a file of the framework as the docs have it:
/// `settings/_settings.scss`. On Windows the compiler joins the path with
/// backslashes.
fn framework_file(name: &str) -> String {
    let name = name.replace('\\', "/");
    name.strip_prefix(EMBEDDED_ROOT)
        .unwrap_or(&name)
        .trim_start_matches('/')
        .to_string()
}

/// The message, the line it is about with a mark under the place, and
/// where the line is.
fn excerpt(message: &str, place: &Place, at: &SpanLoc) -> String {
    let column = at.begin.column.saturating_sub(place.shift);
    let width = if at.end.line == at.begin.line {
        at.end.column.saturating_sub(at.begin.column).max(1)
    } else {
        1
    };
    let number = place.line.to_string();
    let pad = " ".repeat(number.len());
    format!(
        "{message}\n{pad} ╷\n{number} │ {text}\n{pad} │ {indent}{mark}\n{pad} ╵\n{pad} line {number} of {of}",
        text = place.text,
        indent = " ".repeat(column),
        mark = "^".repeat(width),
        of = place.of,
    )
}

/// The text of a message that is one quoted string. The compiler gives
/// `@warn "old theme"` with its quotes.
fn unquoted(message: &str) -> &str {
    message
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .filter(|text| !text.contains('"'))
        .unwrap_or(message)
}

/// Keeps what the Sass says with `@warn` and `@debug`. The compiler prints
/// both to the error output of the process, where a host does not look.
#[derive(Debug)]
pub(super) struct Notes<'a> {
    entry: &'a Entry<'a>,
    said: RefCell<Vec<String>>,
}

impl<'a> Notes<'a> {
    pub fn of(entry: &'a Entry<'a>) -> Self {
        Self {
            entry,
            said: RefCell::new(Vec::new()),
        }
    }

    pub fn into_said(self) -> Vec<String> {
        self.said.into_inner()
    }
}

impl grass::Logger for Notes<'_> {
    fn debug(&self, location: SpanLoc, message: &str) {
        let note = self.entry.note("@debug", &location, message);
        self.said.borrow_mut().push(note);
    }

    fn warn(&self, location: SpanLoc, message: &str) {
        let note = self.entry.note("@warn", &location, unquoted(message));
        self.said.borrow_mut().push(note);
    }
}

#[cfg(test)]
mod tests {
    use super::{framework_file, unquoted};

    #[test]
    fn a_message_that_is_one_string_loses_its_quotes() {
        assert_eq!(unquoted("\"old theme\""), "old theme");
        assert_eq!(unquoted("12px"), "12px");
        // Two strings are not one string.
        assert_eq!(unquoted("\"a\", \"b\""), "\"a\", \"b\"");
    }

    #[test]
    fn a_file_of_the_framework_has_the_same_name_on_every_system() {
        assert_eq!(
            framework_file("/embedded/scss/settings/_settings.scss"),
            "settings/_settings.scss"
        );
        // On Windows the compiler joins the path with backslashes.
        assert_eq!(
            framework_file(r"\embedded\scss\settings\_settings.scss"),
            "settings/_settings.scss"
        );
    }
}
