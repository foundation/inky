use serde::Deserialize;
use std::path::{Path, PathBuf};

const CONFIG_FILENAME: &str = "inky.config.json";

#[derive(Debug, Deserialize, Default)]
pub struct ProjectConfig {
    /// Source directory (maps to input)
    pub src: Option<String>,
    /// Output directory (maps to output)
    pub dist: Option<String>,
    /// Number of grid columns
    pub columns: Option<u32>,
    /// Custom components directory (default: "components")
    pub components: Option<String>,
    /// Path to a JSON file with template merge data
    pub data: Option<String>,
    /// Use hybrid output mode (div + MSO ghost tables)
    pub hybrid: Option<bool>,
    /// Also generate plain text versions (.txt)
    pub plain_text: Option<bool>,
    /// Generate VML bulletproof buttons for Outlook
    pub bulletproof_buttons: Option<bool>,
    /// Validation rules to turn off (see `inky rules`)
    pub disable_rules: Option<Vec<String>>,
    /// Templates are parts of an email, not whole emails
    pub fragment: Option<bool>,
}

/// Parse the text of an `inky.config.json`.
fn parse_config(content: &str) -> Result<ProjectConfig, String> {
    serde_json::from_str(content).map_err(|e| e.to_string())
}

/// Search for `inky.config.json` starting from `start_dir` and walking up to the filesystem root.
/// Returns the parsed config and the directory it was found in.
///
/// A config file that cannot be read or parsed ends the command with an
/// error: building with the defaults instead would hide the mistake.
pub fn load_config(start_dir: &Path) -> Option<(ProjectConfig, PathBuf)> {
    let mut dir = start_dir.to_path_buf();
    loop {
        let candidate = dir.join(CONFIG_FILENAME);
        if candidate.is_file() {
            let config = std::fs::read_to_string(&candidate)
                .map_err(|e| e.to_string())
                .and_then(|content| parse_config(&content))
                .unwrap_or_else(|message| {
                    eprintln!("error: {}: {}", candidate.display(), message);
                    std::process::exit(1);
                });
            return Some((config, dir));
        }
        if !dir.pop() {
            break;
        }
    }
    None
}
