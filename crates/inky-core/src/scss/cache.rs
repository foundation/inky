//! The stylesheets that were compiled, kept by their Sass.
//!
//! A host builds many emails with one theme, so most builds compile Sass
//! that was compiled before. The compile is the slowest step of a build.
//! It also costs memory that never comes back: grass 0.13 does not free
//! the variables, functions and mixins of a stylesheet that defines a
//! function or a mixin (the function holds its scope, and the scope holds
//! the function), and the framework defines both. So each distinct source
//! is compiled once, and a process that sends a thousand emails with one
//! theme pays for one compile.

use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use super::Compiled;
use crate::InkyError;

/// How many stylesheets are kept. One is some tens of kilobytes, and a
/// host has a few themes, not hundreds.
const CAPACITY: usize = 32;

/// Sass functions that give another value on each compile. A source that
/// calls one is compiled each time.
const CHANGING_FUNCTIONS: [&str; 2] = ["random(", "unique-id("];

static KEPT: LazyLock<Mutex<Cache<Compiled>>> = LazyLock::new(|| Mutex::new(Cache::new(CAPACITY)));

/// The CSS of `source` for one of the framework's stylesheets. `compile`
/// runs only when the same source was not compiled before.
pub(super) fn compiled(
    stylesheet: &'static str,
    source: &str,
    compile: impl FnOnce() -> Result<Compiled, InkyError>,
) -> Result<Compiled, InkyError> {
    if CHANGING_FUNCTIONS.iter().any(|name| source.contains(name)) {
        return compile();
    }
    if let Some(found) = kept().get(stylesheet, source) {
        return Ok(found);
    }
    // Not under the lock: two threads may compile the same source once
    // each, and no thread waits for the compile of another.
    let made = compile()?;
    kept().insert(stylesheet, source, made.clone());
    Ok(made)
}

fn kept() -> MutexGuard<'static, Cache<Compiled>> {
    // A panic in another thread leaves the entries whole.
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What was compiled, the least recently used first.
struct Cache<T> {
    capacity: usize,
    entries: Vec<Entry<T>>,
}

struct Entry<T> {
    stylesheet: &'static str,
    source: String,
    compiled: T,
}

impl<T: Clone> Cache<T> {
    fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: Vec::new(),
        }
    }

    fn get(&mut self, stylesheet: &'static str, source: &str) -> Option<T> {
        let at = self.position(stylesheet, source)?;
        let entry = self.entries.remove(at);
        let compiled = entry.compiled.clone();
        self.entries.push(entry);
        Some(compiled)
    }

    fn insert(&mut self, stylesheet: &'static str, source: &str, compiled: T) {
        if let Some(at) = self.position(stylesheet, source) {
            self.entries.remove(at);
        } else if self.entries.len() >= self.capacity {
            self.entries.remove(0);
        }
        self.entries.push(Entry {
            stylesheet,
            source: source.to_string(),
            compiled,
        });
    }

    fn position(&self, stylesheet: &'static str, source: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| entry.stylesheet == stylesheet && entry.source == source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn a_stylesheet_is_kept_by_its_sass() {
        let mut cache = Cache::new(4);
        cache.insert("inky", "$a: 1;", "a{}");
        assert_eq!(cache.get("inky", "$a: 1;"), Some("a{}"));
        assert_eq!(cache.get("inky", "$a: 2;"), None);
    }

    #[test]
    fn the_same_sass_for_another_stylesheet_is_another_entry() {
        let mut cache = Cache::new(4);
        cache.insert("inky", "$a: 1;", "full{}");
        cache.insert("inky-components", "$a: 1;", "components{}");
        assert_eq!(cache.get("inky", "$a: 1;"), Some("full{}"));
        assert_eq!(cache.get("inky-components", "$a: 1;"), Some("components{}"));
    }

    #[test]
    fn the_least_recently_used_stylesheet_makes_room() {
        let mut cache = Cache::new(2);
        cache.insert("inky", "a", "a{}");
        cache.insert("inky", "b", "b{}");
        assert!(cache.get("inky", "a").is_some());
        cache.insert("inky", "c", "c{}");
        assert_eq!(cache.get("inky", "b"), None);
        assert!(cache.get("inky", "a").is_some());
        assert!(cache.get("inky", "c").is_some());
    }

    #[test]
    fn a_source_that_is_kept_again_has_one_entry() {
        let mut cache = Cache::new(2);
        cache.insert("inky", "a", "a{}");
        cache.insert("inky", "a", "a{}");
        cache.insert("inky", "b", "b{}");
        assert!(cache.get("inky", "a").is_some());
        assert!(cache.get("inky", "b").is_some());
    }

    /// Compiles `source` twice, and gives how often the compiler ran.
    fn compiles_of(source: &str, result: fn() -> Result<Compiled, InkyError>) -> usize {
        let compiles = Cell::new(0);
        for _ in 0..2 {
            let _ = compiled("inky", source, || {
                compiles.set(compiles.get() + 1);
                result()
            });
        }
        compiles.get()
    }

    #[test]
    fn the_same_sass_is_compiled_once() {
        let count = compiles_of("$cache-test: once;", || Ok(Compiled::default()));
        assert_eq!(count, 1);
    }

    #[test]
    fn sass_with_a_random_value_is_compiled_each_time() {
        let ok = || Ok(Compiled::default());
        assert_eq!(compiles_of("$cache-test: random(10);", ok), 2);
        assert_eq!(compiles_of("$cache-test: unique-id();", ok), 2);
    }

    #[test]
    fn sass_that_does_not_compile_is_not_kept() {
        let count = compiles_of("$cache-test: {", || Err(InkyError::Scss("no".to_string())));
        assert_eq!(count, 2);
    }
}
