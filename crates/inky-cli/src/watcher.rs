//! The file watcher behind `inky watch` and `inky serve`: what to watch,
//! and what a batch of file events means. What to do about a change is the
//! command's own business.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use colored::Colorize;
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{
    new_debouncer, DebounceEventResult, DebouncedEvent, DebouncedEventBatch, DebouncedEventKind,
    Debouncer,
};

use crate::templates::DataSource;
use crate::util;

/// What changed since the last batch of events.
#[derive(Debug, Default, PartialEq)]
pub struct Changes {
    /// Templates and stylesheets that changed or went away, each once.
    pub files: Vec<PathBuf>,
    /// The watcher lost events, so there is no list to go by: everything
    /// may have changed.
    pub rescan: bool,
    /// The merge data changed.
    pub data: bool,
}

pub struct Watcher {
    // Dropping the debouncer stops the watch.
    _debouncer: Debouncer<RecommendedWatcher>,
    events: mpsc::Receiver<DebounceEventResult>,
    data_path: Option<PathBuf>,
    ignore: Option<PathBuf>,
}

impl Watcher {
    /// Watch the templates in `input`, the directories of the partials,
    /// layouts and stylesheets they refer to, and the merge data.
    /// Changes under `ignore` (the output directory) are not reported.
    pub fn start(
        input: &Path,
        data_path: Option<&Path>,
        ignore: Option<&Path>,
    ) -> Result<Self, String> {
        let (tx, events) = mpsc::channel();
        let mut debouncer = new_debouncer(Duration::from_millis(300), tx)
            .map_err(|e| format!("Failed to create file watcher: {}", e))?;

        debouncer
            .watcher()
            .watch(input, RecursiveMode::Recursive)
            .map_err(|e| format!("Failed to watch directory '{}': {}", input.display(), e))?;

        // A data file is watched through its directory: editors replace the
        // file on save, which ends a watch on the file itself. Only the
        // directory itself is watched then, not everything under it.
        if let Some(data) = data_path {
            let target = data_watch_target(data);
            let mode = if data.is_dir() {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            };
            eprintln!("  {} {} (data)", "watching".cyan().bold(), data.display());
            if let Err(e) = debouncer.watcher().watch(&target, mode) {
                eprintln!(
                    "  {} Failed to watch data path '{}': {}",
                    "warning:".yellow().bold(),
                    target.display(),
                    e
                );
            }
        }

        for dir in util::find_include_dirs(input) {
            if dir == input {
                continue;
            }
            eprintln!("  {} {}", "watching".cyan().bold(), dir.display());
            if let Err(e) = debouncer.watcher().watch(&dir, RecursiveMode::Recursive) {
                eprintln!(
                    "  {} Failed to watch include directory '{}': {}",
                    "warning:".yellow().bold(),
                    dir.display(),
                    e
                );
            }
        }

        Ok(Self {
            _debouncer: debouncer,
            events,
            data_path: data_path.map(Path::to_path_buf),
            ignore: ignore.map(Path::to_path_buf),
        })
    }

    /// Call `on_change` for each batch of changes, until the watch ends.
    /// Returns why it ended.
    pub fn run(self, mut on_change: impl FnMut(Changes)) -> String {
        loop {
            match self.events.recv() {
                Ok(Ok(DebouncedEventBatch::Events(events))) => on_change(changes(
                    &events,
                    self.data_path.as_deref(),
                    self.ignore.as_deref(),
                )),
                Ok(Ok(DebouncedEventBatch::Rescan)) => on_change(Changes {
                    rescan: true,
                    ..Changes::default()
                }),
                Ok(Ok(_)) => {}
                Ok(Err(error)) => {
                    eprintln!("  {} watch error: {}", "error:".red().bold(), error);
                }
                Err(e) => return format!("Watch channel closed: {}", e),
            }
        }
    }
}

/// The directory to watch for changes to the merge data.
fn data_watch_target(data: &Path) -> PathBuf {
    let data = std::fs::canonicalize(data).unwrap_or(data.to_path_buf());
    if data.is_dir() {
        return data;
    }
    match data.parent() {
        // `data.json` has an empty parent, which cannot be watched
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// Read the meaning of a batch of file events.
fn changes(events: &[DebouncedEvent], data_path: Option<&Path>, ignore: Option<&Path>) -> Changes {
    let canonical = |path: &Path| std::fs::canonicalize(path).unwrap_or(path.to_path_buf());
    let data_path = data_path.map(canonical);
    let mut changes = Changes::default();

    for event in events {
        let path = &event.path;
        // What a rebuild writes must not start the next rebuild, also when
        // the output directory is inside the data directory.
        if ignore.is_some_and(|dir| path.starts_with(dir)) {
            continue;
        }
        if let Some(data) = &data_path {
            let path = canonical(path);
            if path == *data || (data.is_dir() && path.starts_with(data)) {
                changes.data = true;
                continue;
            }
        }
        // A file that is still being written comes back when it is done.
        let done = matches!(event.kind, DebouncedEventKind::Any);
        if done && util::is_watchable_file(path) && !changes.files.contains(path) {
            changes.files.push(path.clone());
        }
    }
    changes
}

/// Read the merge data again after it changed. Data that cannot be read
/// leaves `data` as it was: the templates keep their last good data.
/// True when there is new data.
pub fn reload_data(data: &mut DataSource, data_path: Option<&Path>) -> bool {
    match DataSource::load(data_path) {
        Ok(fresh) => {
            *data = fresh;
            true
        }
        Err(message) => {
            eprintln!(
                "  {} {} (keeping the last data that was read)",
                "error:".red().bold(),
                message
            );
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(path: &Path) -> DebouncedEvent {
        DebouncedEvent {
            path: path.to_path_buf(),
            kind: DebouncedEventKind::Any,
        }
    }

    /// A project on disk: the paths are compared in their canonical form.
    fn site(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["src", "data", "dist"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        std::fs::write(dir.join("src/a.inky"), "<p>a</p>").unwrap();
        std::fs::write(dir.join("data/a.json"), "{}").unwrap();
        std::fs::canonicalize(&dir).unwrap()
    }

    #[test]
    fn a_data_file_is_watched_through_its_directory() {
        let dir = site("inky-watcher-target");
        assert_eq!(
            data_watch_target(&dir.join("data/a.json")),
            dir.join("data")
        );
        assert_eq!(data_watch_target(&dir.join("data")), dir.join("data"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_data_file_named_without_a_directory_is_watched_through_the_current_one() {
        // `--data data.json`: the path has no directory part to watch.
        let target = data_watch_target(Path::new("no-such-data-file.json"));
        assert_eq!(target, Path::new("."));
    }

    #[test]
    fn a_changed_template_is_listed_once() {
        let dir = site("inky-watcher-once");
        let file = dir.join("src/a.inky");
        let found = changes(&[event(&file), event(&file)], None, None);
        assert_eq!(found.files, [file]);
        assert!(!found.data && !found.rescan);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_file_that_is_not_a_template_or_a_stylesheet_is_not_a_change() {
        let dir = site("inky-watcher-other");
        let found = changes(&[event(&dir.join("src/notes.txt"))], None, None);
        assert_eq!(found, Changes::default());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_file_that_is_still_being_written_is_not_a_change_yet() {
        let dir = site("inky-watcher-continuous");
        let writing = DebouncedEvent {
            path: dir.join("src/a.inky"),
            kind: DebouncedEventKind::AnyContinuous,
        };
        assert_eq!(changes(&[writing], None, None), Changes::default());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_change_in_the_data_is_a_data_change_and_not_a_file() {
        let dir = site("inky-watcher-data");
        let data = dir.join("data");
        let in_dir = changes(&[event(&data.join("a.json"))], Some(&data), None);
        assert!(in_dir.data && in_dir.files.is_empty());
        let the_file = data.join("a.json");
        let as_file = changes(&[event(&the_file)], Some(&the_file), None);
        assert!(as_file.data && as_file.files.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn what_a_rebuild_writes_is_not_a_change() {
        let dir = site("inky-watcher-output");
        let dist = dir.join("dist");
        std::fs::write(dist.join("a.html"), "<p>a</p>").unwrap();
        let found = changes(&[event(&dist.join("a.html"))], None, Some(&dist));
        assert_eq!(found, Changes::default());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn output_inside_the_data_directory_does_not_count_as_a_data_change() {
        // The project directory is the data directory and holds the output:
        // every rebuild would be a data change, and so the next rebuild.
        let dir = site("inky-watcher-loop");
        let dist = dir.join("dist");
        std::fs::write(dist.join("a.html"), "<p>a</p>").unwrap();
        let found = changes(&[event(&dist.join("a.html"))], Some(&dir), Some(&dist));
        assert_eq!(found, Changes::default());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn data_that_cannot_be_read_keeps_the_last_data() {
        let dir = site("inky-watcher-reload");
        let file = dir.join("data/a.json");
        std::fs::write(&file, r#"{"name": "Joe"}"#).unwrap();
        let mut data = DataSource::None;
        assert!(reload_data(&mut data, Some(&file)));
        assert_eq!(data.global().unwrap()["name"], "Joe");

        std::fs::write(&file, "{not json").unwrap();
        assert!(!reload_data(&mut data, Some(&file)));
        assert_eq!(data.global().unwrap()["name"], "Joe");
        std::fs::remove_dir_all(&dir).ok();
    }
}
