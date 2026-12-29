//! What a command was asked to work on: template files, or the text on
//! stdin. `build`, `validate` and `spam-check` all take either, so they all
//! go through here.

use std::io::Read;
use std::path::{Path, PathBuf};

use inky_core::build::{Builder, Built};
use inky_core::pipeline::PipelineError;

use crate::templates::{self, DataSource};

/// One template to work on.
pub enum Input {
    File {
        path: PathBuf,
        /// The directory the path is relative to: per-template data files
        /// and output paths are matched against it.
        root: PathBuf,
    },
    Stdin(String),
}

impl Input {
    /// The name of the template in messages and in JSON output.
    pub fn label(&self) -> String {
        match self {
            Self::File { path, .. } => path.display().to_string(),
            Self::Stdin(_) => "stdin".to_string(),
        }
    }

    /// Build the template. Text from stdin is built as if it were a file in
    /// the current directory.
    pub fn build(&self, builder: &Builder, data: &DataSource) -> Result<Built, PipelineError> {
        match self {
            Self::File { path, root } => templates::build_file(builder, path, root, data),
            Self::Stdin(html) => {
                let cwd = std::env::current_dir().ok();
                builder.build(html, cwd.as_deref(), data.global())
            }
        }
    }
}

/// Everything a command was asked to work on.
pub struct Inputs {
    pub items: Vec<Input>,
    /// The directory, when the command was given one.
    pub dir: Option<PathBuf>,
}

impl Inputs {
    /// A directory gives its template files, without those under `exclude`
    /// (the output directory). A file gives itself. No path gives stdin.
    pub fn gather(input: Option<&Path>, exclude: Option<&Path>) -> Result<Self, String> {
        let Some(path) = input else {
            let mut html = String::new();
            std::io::stdin()
                .read_to_string(&mut html)
                .map_err(|e| format!("Failed to read stdin: {}", e))?;
            return Ok(Self {
                items: vec![Input::Stdin(html)],
                dir: None,
            });
        };
        if path.is_dir() {
            let items = templates::find(path, exclude)
                .into_iter()
                .map(|file| Input::File {
                    path: file,
                    root: path.to_path_buf(),
                })
                .collect();
            return Ok(Self {
                items,
                dir: Some(path.to_path_buf()),
            });
        }
        Ok(Self {
            items: vec![Input::File {
                path: path.to_path_buf(),
                root: path.parent().unwrap_or(Path::new(".")).to_path_buf(),
            }],
            dir: None,
        })
    }

    /// Say that a directory holds no templates. True when it does not.
    pub fn warn_if_empty(&self) -> bool {
        if let (true, Some(dir)) = (self.items.is_empty(), &self.dir) {
            use colored::Colorize;
            eprintln!(
                "{} No .inky or .html files found in {}",
                "warning:".yellow().bold(),
                dir.display()
            );
        }
        self.items.is_empty()
    }
}
