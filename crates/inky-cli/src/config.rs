use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;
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
    /// Which Inky styles to use: "full" (default, or true), "components",
    /// or "none" (or false)
    #[serde(default, deserialize_with = "css_mode")]
    pub framework_css: Option<String>,
    /// Theme variables for the stylesheet, e.g. {"primary-color": "#F97318"}.
    /// A value is a string or a number.
    #[serde(default, deserialize_with = "variables")]
    pub variables: Option<BTreeMap<String, String>>,
}

/// Read `framework_css`: the name of a mode, or true (full) or false (none).
fn css_mode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    match Option::<serde_json::Value>::deserialize(deserializer)? {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Bool(true)) => Ok(Some("full".to_string())),
        Some(serde_json::Value::Bool(false)) => Ok(Some("none".to_string())),
        Some(serde_json::Value::String(name)) => Ok(Some(name)),
        Some(_) => Err(serde::de::Error::custom(
            "framework_css must be \"full\", \"components\", \"none\", true or false",
        )),
    }
}

/// Read `variables`: each value is a string or a number.
fn variables<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<BTreeMap<String, String>>, D::Error> {
    let Some(map) = Option::<BTreeMap<String, serde_json::Value>>::deserialize(deserializer)?
    else {
        return Ok(None);
    };
    let mut variables = BTreeMap::new();
    for (name, value) in map {
        let value = match value {
            serde_json::Value::String(text) => text,
            serde_json::Value::Number(number) => number.to_string(),
            _ => {
                return Err(serde::de::Error::custom(format!(
                    "the value of variable \"{}\" must be a string or a number",
                    name
                )))
            }
        };
        variables.insert(name, value);
    }
    Ok(Some(variables))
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
