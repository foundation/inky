//! What to build and how: `inky.config.json` and the command line, as one
//! thing. The file gives the defaults of a project, a flag wins over the
//! file, and every command that builds reads the result.

use std::path::{Path, PathBuf};

use clap::Args;
use inky_core::build::{BuildOptions, Builder};
use inky_core::pipeline::FrameworkCss;
use inky_core::OutputMode;
use serde::Deserialize;

use crate::templates::DataSource;

const CONFIG_FILENAME: &str = "inky.config.json";

/// The flags that decide how templates are built. `build`, `watch` and
/// `serve` take the same ones.
#[derive(Args, Default)]
pub struct BuildFlags {
    /// Number of columns in the grid (default: 12)
    #[arg(long)]
    pub columns: Option<u32>,

    /// Skip CSS inlining (inlining is on by default)
    #[arg(long)]
    pub no_inline_css: bool,

    /// Skip injecting framework CSS (Inky styles are included by default)
    #[arg(long)]
    pub no_framework_css: bool,

    /// Use only the styles of the grid and the components: no typography
    /// and no page styles, so text keeps the look of the email around it
    #[arg(long, conflicts_with = "no_framework_css")]
    pub components_css: bool,

    /// Set a theme variable of the stylesheet (repeat for more)
    #[arg(long = "var", value_name = "NAME=VALUE")]
    pub vars: Vec<String>,

    /// JSON file or directory for template merge data (file = global, directory = per-template)
    #[arg(long)]
    pub data: Option<PathBuf>,

    /// Use hybrid output mode (div + MSO ghost tables instead of pure tables)
    #[arg(long)]
    pub hybrid: bool,

    /// Generate VML bulletproof buttons for Outlook
    #[arg(long)]
    pub bulletproof_buttons: bool,

    /// Turn a validation rule off (repeat, or separate ids with commas; see `inky rules`)
    #[arg(long, value_name = "RULE", value_delimiter = ',')]
    pub disable: Vec<String>,

    /// The template is a part of an email: the output gets no <html>,
    /// <head> or <body>, and the rules for a whole email are skipped
    #[arg(long)]
    pub fragment: bool,

    /// Leave out the rules of the stylesheet for classes the email does
    /// not use
    #[arg(long)]
    pub trim_css: bool,

    /// Write the CSS that inlining leaves over to a .css file beside each
    /// HTML file, not into the HTML
    #[arg(long)]
    pub separate_css: bool,
}

/// The names of the fields of [`Paths`].
const PATH_KEYS: &[&str] = &["src", "dist", "data", "components"];

/// The keys of `inky.config.json` that say where things are. The other
/// keys are build options: see [`BuildOptions::from_json`].
#[derive(Debug, Deserialize, Default)]
struct Paths {
    /// Source directory (maps to input)
    src: Option<String>,
    /// Output directory (maps to output)
    dist: Option<String>,
    /// JSON file or directory with template merge data
    data: Option<String>,
    /// Custom components directory (default: "components")
    components: Option<String>,
}

/// Parse the text of an `inky.config.json`.
fn parse_config(content: &str) -> Result<(Paths, BuildOptions), String> {
    let value: serde_json::Value = serde_json::from_str(content).map_err(|e| e.to_string())?;
    let paths = Paths::deserialize(&value).map_err(|e| e.to_string())?;
    let options = BuildOptions::from_json(&value)?;
    // A misspelled key would otherwise change nothing, without a word.
    crate::report::print_warnings(&BuildOptions::unknown_keys(&value, PATH_KEYS));
    Ok((paths, options))
}

/// Search for `inky.config.json` starting from `start_dir` and walking up to
/// the filesystem root. Returns the parsed config and the directory it was
/// found in.
///
/// A config file that cannot be read or parsed is an error: building with
/// the defaults instead would hide the mistake.
fn load_config(start_dir: &Path) -> Result<Option<(Paths, BuildOptions, PathBuf)>, String> {
    let mut dir = start_dir.to_path_buf();
    loop {
        let candidate = dir.join(CONFIG_FILENAME);
        if candidate.is_file() {
            let (paths, options) = std::fs::read_to_string(&candidate)
                .map_err(|e| e.to_string())
                .and_then(|content| parse_config(&content))
                .map_err(|message| format!("{}: {}", candidate.display(), message))?;
            return Ok(Some((paths, options, dir)));
        }
        if !dir.pop() {
            return Ok(None);
        }
    }
}

/// Find the project config by checking (in order):
/// 1. The input path itself (if it's a directory with inky.config.json)
/// 2. Searching upward from the input path
/// 3. Searching upward from cwd
fn find_config(input: Option<&Path>) -> Result<Option<(Paths, BuildOptions, PathBuf)>, String> {
    if let Some(path) = input {
        let dir = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        if let Some(found) = load_config(dir)? {
            return Ok(Some(found));
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    load_config(&cwd)
}

/// What a command builds, and how.
pub struct Project {
    pub input: Option<PathBuf>,
    pub output: Option<PathBuf>,
    /// JSON file or directory with the merge data.
    pub data: Option<PathBuf>,
    pub options: BuildOptions,
}

impl Project {
    /// The project of a command: its config file, if there is one, with the
    /// paths the command line gave on top.
    ///
    /// The paths in the config file are relative to the file. When the
    /// input is the project directory itself, the config's `src` is built.
    pub fn load(input: Option<PathBuf>, output: Option<PathBuf>) -> Result<Self, String> {
        let config = find_config(input.as_deref())?;
        Ok(Self::from_config(input, output, config))
    }

    fn from_config(
        input: Option<PathBuf>,
        output: Option<PathBuf>,
        config: Option<(Paths, BuildOptions, PathBuf)>,
    ) -> Self {
        let Some((paths, mut options, base)) = config else {
            return Self {
                input,
                output,
                data: None,
                options: BuildOptions::default(),
            };
        };
        if let Some(dir) = &paths.components {
            let dir = base.join(dir);
            options.components_dir = std::fs::canonicalize(&dir)
                .unwrap_or(dir)
                .to_string_lossy()
                .into_owned();
        }
        let src = paths.src.map(|src| base.join(src));
        let input = match input {
            Some(path) if path == base => src,
            Some(path) => Some(path),
            None => src,
        };
        Self {
            input,
            output: output.or(paths.dist.map(|dist| base.join(dist))),
            data: paths.data.map(|data| base.join(data)),
            options,
        }
    }

    /// Put the flags of the command line on top of the config file, then
    /// check the result. An unknown rule id or a variable that is not a
    /// plain value stops the command: a typo must not silently leave a rule
    /// on or a color unchanged.
    pub fn apply(&mut self, flags: BuildFlags) -> Result<(), String> {
        let options = &mut self.options;
        if let Some(columns) = flags.columns {
            options.columns = columns;
        }
        if flags.no_inline_css {
            options.inline_css = false;
        }
        if flags.no_framework_css {
            options.framework_css = FrameworkCss::None;
        } else if flags.components_css {
            options.framework_css = FrameworkCss::Components;
        }
        if flags.hybrid {
            options.output_mode = OutputMode::Hybrid;
        }
        if flags.bulletproof_buttons {
            options.bulletproof_buttons = true;
        }
        options.fragment |= flags.fragment;
        options.trim_css |= flags.trim_css;
        options.separate_css |= flags.separate_css;
        options.disabled_rules.extend(flags.disable);
        options
            .validate_options()
            .check()
            .map_err(|message| format!("{message}. Run `inky rules` for the list"))?;

        // The config file's variables first, then `--var`, so a flag wins.
        for var in flags.vars {
            let Some((name, value)) = var.split_once('=') else {
                return Err(format!(
                    "--var takes NAME=VALUE, for example --var primary-color=#F97318 (got '{var}')"
                ));
            };
            options.variables.push((
                name.trim().trim_start_matches('$').to_string(),
                value.to_string(),
            ));
        }
        inky_core::scss::variables_scss(&options.variables).map_err(|e| e.to_string())?;

        if flags.data.is_some() {
            self.data = flags.data;
        }
        Ok(())
    }

    pub fn builder(&self) -> Builder {
        Builder::new(&self.options)
    }

    /// The builder of a command that writes no files: the CSS that
    /// `separate_css` would put in a file of its own stays in the HTML.
    pub fn builder_without_files(&self) -> Builder {
        Builder::new(&BuildOptions {
            separate_css: false,
            ..self.options.clone()
        })
    }

    pub fn data_source(&self) -> Result<DataSource, String> {
        DataSource::load(self.data.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(json: &str, base: &str) -> Option<(Paths, BuildOptions, PathBuf)> {
        let (paths, options) = parse_config(json).expect("config");
        Some((paths, options, PathBuf::from(base)))
    }

    fn project(json: &str) -> Project {
        Project::from_config(None, None, config(json, "/site"))
    }

    #[test]
    fn a_command_without_a_config_file_builds_with_the_defaults() {
        let project = Project::from_config(Some("a.inky".into()), None, None);
        assert_eq!(project.input, Some(PathBuf::from("a.inky")));
        assert_eq!(project.output, None);
        assert_eq!(project.options.columns, 12);
        assert!(project.options.inline_css);
    }

    #[test]
    fn the_paths_of_the_config_file_are_relative_to_it() {
        let project = project(r#"{"src": "src", "dist": "dist", "data": "data"}"#);
        assert_eq!(project.input, Some(PathBuf::from("/site/src")));
        assert_eq!(project.output, Some(PathBuf::from("/site/dist")));
        assert_eq!(project.data, Some(PathBuf::from("/site/data")));
    }

    #[test]
    fn the_paths_of_the_command_line_win_over_the_config_file() {
        let project = Project::from_config(
            Some("/site/src/one.inky".into()),
            Some("out".into()),
            config(r#"{"src": "src", "dist": "dist"}"#, "/site"),
        );
        assert_eq!(project.input, Some(PathBuf::from("/site/src/one.inky")));
        assert_eq!(project.output, Some(PathBuf::from("out")));
    }

    #[test]
    fn the_project_directory_as_the_input_builds_its_src() {
        let project = Project::from_config(
            Some("/site".into()),
            None,
            config(r#"{"src": "emails"}"#, "/site"),
        );
        assert_eq!(project.input, Some(PathBuf::from("/site/emails")));
    }

    #[test]
    fn the_config_file_sets_the_build_options() {
        let project = project(
            r##"{"columns": 16, "hybrid": true, "plain_text": true, "bulletproof_buttons": true,
                "fragment": true, "inline_css": false, "framework_css": "components",
                "disable_rules": ["missing-alt"], "variables": {"primary-color": "#F97318", "width": 620}}"##,
        );
        let options = &project.options;
        assert_eq!(options.columns, 16);
        assert_eq!(options.output_mode, OutputMode::Hybrid);
        assert!(options.plain_text && options.bulletproof_buttons && options.fragment);
        assert!(!options.inline_css);
        assert_eq!(options.framework_css, FrameworkCss::Components);
        assert_eq!(options.disabled_rules, ["missing-alt"]);
        assert_eq!(
            options.variables,
            [
                ("primary-color".to_string(), "#F97318".to_string()),
                ("width".to_string(), "620".to_string())
            ]
        );
    }

    #[test]
    fn a_stylesheet_mode_in_the_config_file_may_be_true_or_false() {
        assert_eq!(
            project(r#"{"framework_css": false}"#).options.framework_css,
            FrameworkCss::None
        );
        assert_eq!(
            project(r#"{"framework_css": true}"#).options.framework_css,
            FrameworkCss::Full
        );
    }

    #[test]
    fn a_config_value_of_the_wrong_kind_is_an_error_that_names_the_key() {
        for (json, key) in [
            (r#"{"columns": "twelve"}"#, "columns"),
            (r#"{"hybrid": "yes"}"#, "hybrid"),
            (r#"{"framework_css": "tiny"}"#, "tiny"),
            (r#"{"variables": {"primary-color": true}}"#, "primary-color"),
            (r#"{"disable_rules": "missing-alt"}"#, "disable_rules"),
        ] {
            let error = parse_config(json).unwrap_err();
            assert!(error.contains(key), "{json}: {error}");
        }
    }

    #[test]
    fn a_flag_wins_over_the_config_file() {
        let mut project = project(
            r##"{"columns": 16, "framework_css": "components", "data": "data",
                "disable_rules": ["missing-alt"], "variables": {"primary-color": "#F97318"}}"##,
        );
        project
            .apply(BuildFlags {
                columns: Some(8),
                no_framework_css: true,
                no_inline_css: true,
                hybrid: true,
                fragment: true,
                data: Some("other.json".into()),
                disable: vec!["button-no-href".to_string()],
                vars: vec!["$primary-color=#000000".to_string()],
                ..BuildFlags::default()
            })
            .unwrap();
        let options = &project.options;
        assert_eq!(options.columns, 8);
        assert_eq!(options.framework_css, FrameworkCss::None);
        assert!(!options.inline_css && options.fragment);
        assert_eq!(options.output_mode, OutputMode::Hybrid);
        assert_eq!(project.data, Some(PathBuf::from("other.json")));
        // Both lists are kept: the flag adds to the file
        assert_eq!(options.disabled_rules, ["missing-alt", "button-no-href"]);
        // The stylesheet reads the last value of a variable
        assert_eq!(
            options.variables.last().unwrap(),
            &("primary-color".to_string(), "#000000".to_string())
        );
    }

    #[test]
    fn no_flags_leave_the_config_file_as_it_is() {
        let mut project = project(r#"{"columns": 16, "hybrid": true, "inline_css": false}"#);
        project.apply(BuildFlags::default()).unwrap();
        assert_eq!(project.options.columns, 16);
        assert_eq!(project.options.output_mode, OutputMode::Hybrid);
        assert!(!project.options.inline_css);
    }

    #[test]
    fn an_unknown_rule_or_a_bad_variable_stops_the_command() {
        let apply = |flags: BuildFlags| {
            let mut project = Project::from_config(None, None, None);
            project.apply(flags).unwrap_err()
        };
        let rule = apply(BuildFlags {
            disable: vec!["nope".to_string()],
            ..BuildFlags::default()
        });
        assert!(
            rule.contains("'nope'") && rule.contains("inky rules"),
            "{rule}"
        );
        let shape = apply(BuildFlags {
            vars: vec!["nope".to_string()],
            ..BuildFlags::default()
        });
        assert!(shape.starts_with("--var takes NAME=VALUE"), "{shape}");
        let value = apply(BuildFlags {
            vars: vec!["primary-color=red; x".to_string()],
            ..BuildFlags::default()
        });
        assert!(value.contains("primary-color"), "{value}");
    }

    #[test]
    fn a_rule_id_in_the_config_file_is_checked_too() {
        let mut project = project(r#"{"disable_rules": ["nope"]}"#);
        assert!(project.apply(BuildFlags::default()).is_err());
    }
}
