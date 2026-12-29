//! Template files: finding them, the merge data that goes with each one,
//! and building one. The build itself is `inky_core::build::Builder`.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use inky_core::build::{Builder, Built};
use inky_core::pipeline::PipelineError;
use inky_core::InkyError;
use serde_json::Value;

/// Where the merge data of the templates comes from.
pub enum DataSource {
    /// No data: merge tags pass through untouched.
    None,
    /// One JSON file for every template.
    File(Value),
    /// A directory with a JSON file for each template: `data/welcome.json`
    /// for `welcome.inky`.
    Directory(PathBuf),
}

impl DataSource {
    /// Read what a `--data` path points to: a file or a directory.
    pub fn load(path: Option<&Path>) -> Result<Self, String> {
        let Some(path) = path else {
            return Ok(Self::None);
        };
        if path.is_dir() {
            Ok(Self::Directory(path.to_path_buf()))
        } else if path.is_file() {
            read_data_file(path).map(Self::File)
        } else {
            Err(format!("Data path '{}' does not exist", path.display()))
        }
    }

    /// The data for a template that is not a file (stdin): the one file,
    /// if there is one.
    pub fn global(&self) -> Option<&Value> {
        match self {
            Self::File(data) => Some(data),
            _ => None,
        }
    }

    /// The data for one template file. A template without a data file of
    /// its own in the directory has no data.
    pub fn for_file(
        &self,
        file: &Path,
        input_dir: &Path,
    ) -> Result<Option<Cow<'_, Value>>, String> {
        match self {
            Self::None => Ok(None),
            Self::File(data) => Ok(Some(Cow::Borrowed(data))),
            Self::Directory(dir) => {
                let Ok(relative) = file.strip_prefix(input_dir) else {
                    return Ok(None);
                };
                let json_path = dir.join(relative).with_extension("json");
                if json_path.is_file() {
                    read_data_file(&json_path).map(|data| Some(Cow::Owned(data)))
                } else {
                    Ok(None)
                }
            }
        }
    }
}

/// Read one JSON data file. A file that cannot be read or is not JSON is an
/// error everywhere: a template built without its data looks finished and
/// is not.
fn read_data_file(path: &Path) -> Result<Value, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read data file {}: {}", path.display(), e))?;
    serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse data file {}: {}", path.display(), e))
}

/// Read a template file, find its merge data and build it. `input_dir` is
/// the directory the data files are matched against.
pub fn build_file(
    builder: &Builder,
    file: &Path,
    input_dir: &Path,
    data: &DataSource,
) -> Result<Built, PipelineError> {
    let fail = |error: InkyError| PipelineError::new(error, Vec::new());
    let html = std::fs::read_to_string(file).map_err(|e| {
        fail(InkyError::Io(format!(
            "Failed to read {}: {}",
            file.display(),
            e
        )))
    })?;
    let file_data = data
        .for_file(file, input_dir)
        .map_err(|message| fail(InkyError::Data(message)))?;
    builder.build(&html, file.parent(), file_data.as_deref())
}

/// Find template files under `input_dir`, excluding anything under
/// `exclude_dir` (the output directory). Prevents `"src": ".", "dist": "dist"`
/// from re-ingesting built output (`dist/dist/dist/…`).
pub fn find(input_dir: &Path, exclude_dir: Option<&Path>) -> Vec<PathBuf> {
    let exclude = exclude_dir.map(|d| std::fs::canonicalize(d).unwrap_or_else(|_| d.to_path_buf()));
    crate::util::find_files(input_dir, crate::util::TEMPLATE_EXTENSIONS)
        .into_iter()
        .filter(|f| {
            let Some(ref ex) = exclude else { return true };
            let canonical = std::fs::canonicalize(f).unwrap_or_else(|_| f.clone());
            !canonical.starts_with(ex)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use inky_core::build::BuildOptions;
    use inky_core::pipeline::FrameworkCss;

    fn write(dir: &Path, name: &str, content: &str) {
        let p = dir.join(name);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(p, content).unwrap();
    }

    fn no_css_builder() -> Builder {
        Builder::new(&BuildOptions {
            inline_css: false,
            framework_css: FrameworkCss::None,
            ..BuildOptions::default()
        })
    }

    #[test]
    fn build_file_resolves_directory_data_per_template() {
        let dir = std::env::temp_dir().join("inky-builder-dirdata");
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "src/welcome.inky", "<p>Hi {{ name }}</p>");
        write(&dir, "data/welcome.json", r#"{"name": "Joe"}"#);
        let built = build_file(
            &no_css_builder(),
            &dir.join("src/welcome.inky"),
            &dir.join("src"),
            &DataSource::Directory(dir.join("data")),
        )
        .unwrap();
        assert!(
            built.html.contains("Hi Joe"),
            "directory data not applied: {}",
            built.html
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_template_without_a_data_file_in_the_directory_has_no_data() {
        let dir = std::env::temp_dir().join("inky-builder-nodata");
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "src/welcome.inky", "<p>Hi {{ name }}</p>");
        std::fs::create_dir_all(dir.join("data")).unwrap();
        let built = build_file(
            &no_css_builder(),
            &dir.join("src/welcome.inky"),
            &dir.join("src"),
            &DataSource::Directory(dir.join("data")),
        )
        .unwrap();
        assert!(built.html.contains("Hi {{ name }}"), "{}", built.html);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_data_file_that_is_not_json_fails_the_build_of_its_template() {
        // Building the email with its blanks not filled in would hide the
        // mistake: `--data file.json` already stops on a file like this.
        let dir = std::env::temp_dir().join("inky-builder-baddata");
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "src/welcome.inky", "<p>Hi {{ name }}</p>");
        write(&dir, "data/welcome.json", "{not json");
        let err = build_file(
            &no_css_builder(),
            &dir.join("src/welcome.inky"),
            &dir.join("src"),
            &DataSource::Directory(dir.join("data")),
        )
        .unwrap_err();
        assert!(matches!(err.error, InkyError::Data(_)));
        assert!(err.to_string().contains("welcome.json"), "{err}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_data_path_is_a_file_a_directory_or_an_error() {
        let dir = std::env::temp_dir().join("inky-builder-datapath");
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "data.json", r#"{"name": "Joe"}"#);
        write(&dir, "bad.json", "{not json");
        assert!(matches!(DataSource::load(None), Ok(DataSource::None)));
        assert!(matches!(
            DataSource::load(Some(&dir)),
            Ok(DataSource::Directory(_))
        ));
        let file = DataSource::load(Some(&dir.join("data.json"))).ok().unwrap();
        assert_eq!(file.global().unwrap()["name"], "Joe");
        let bad = DataSource::load(Some(&dir.join("bad.json"))).err().unwrap();
        assert!(bad.starts_with("Failed to parse data file"), "{bad}");
        let missing = DataSource::load(Some(&dir.join("nope.json")))
            .err()
            .unwrap();
        assert!(missing.contains("does not exist"), "{missing}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_container_and_preheader_in_the_layout_count_for_the_template() {
        let dir = std::env::temp_dir().join("inky-builder-layout-rules");
        let _ = std::fs::remove_dir_all(&dir);
        write(
            &dir,
            "layout.html",
            "<html><head></head><body><preheader>Hi</preheader><container><yield></container></body></html>",
        );
        write(
            &dir,
            "page.inky",
            "<layout src=\"layout.html\">\n<row><column>Body</column></row>",
        );
        let built = build_file(
            &no_css_builder(),
            &dir.join("page.inky"),
            &dir,
            &DataSource::None,
        )
        .unwrap();
        let rules: Vec<&str> = built.diagnostics.iter().map(|d| d.rule).collect();
        assert!(!rules.contains(&"missing-container"), "{rules:?}");
        assert!(!rules.contains(&"missing-preheader"), "{rules:?}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn find_excludes_an_output_dir_inside_the_input() {
        let dir = std::env::temp_dir().join("inky-builder-recursion");
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "a.html", "<p>a</p>");
        write(&dir, "dist/a.html", "<p>built</p>");
        let files = find(&dir, Some(&dir.join("dist")));
        assert_eq!(
            files.len(),
            1,
            "dist/ contents must be excluded: {:?}",
            files
        );
        assert!(files[0].ends_with("a.html") && !files[0].to_string_lossy().contains("dist"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_build_that_fails_keeps_its_warnings() {
        let dir = std::env::temp_dir().join("inky-e5-builder-warn");
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "src/t.html",
            "<link rel=\"stylesheet\" href=\"nope.scss\"><style type=\"text/scss\">$broken: {</style><p>x</p>");
        let builder = Builder::new(&BuildOptions {
            inline_css: false,
            ..BuildOptions::default()
        });
        let err = build_file(
            &builder,
            &dir.join("src/t.html"),
            &dir.join("src"),
            &DataSource::None,
        )
        .unwrap_err();
        assert_eq!(err.warnings.len(), 1, "warnings must survive build failure");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_io_error_with_a_message() {
        let err = build_file(
            &no_css_builder(),
            Path::new("/nonexistent/inky/file.html"),
            Path::new("/nonexistent/inky"),
            &DataSource::None,
        )
        .unwrap_err();
        assert!(matches!(err.error, InkyError::Io(_)));
        assert!(err
            .to_string()
            .starts_with("Failed to read /nonexistent/inky/file.html"));
        assert!(err.warnings.is_empty());
    }
}
