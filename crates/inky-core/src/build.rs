//! One build of one template: the pipeline, then validation, the plain text
//! version and the list of components used.
//!
//! `inky build`, `inky watch`, `inky serve` and the C library all build
//! through [`Builder`], from one [`BuildOptions`]. An option added here
//! reaches each of them.

use std::path::Path;

use crate::catalog::{self, ComponentUse};
use crate::include::{FileIncludeResolver, IncludeResolver};
use crate::json::Fields;
use crate::pipeline::{FrameworkCss, Pipeline, PipelineError, PipelineOptions};
use crate::validate::{self, Diagnostic, ValidateOptions};
use crate::{plaintext, Config, OutputMode};

/// Everything that decides how a template is built.
#[derive(Debug, Clone)]
pub struct BuildOptions {
    /// Number of columns in the grid.
    pub columns: u32,
    /// Tables, or divs with ghost tables for Outlook.
    pub output_mode: OutputMode,
    /// Give buttons a VML version for Outlook.
    pub bulletproof_buttons: bool,
    /// Move the CSS of `<style>` blocks into `style` attributes.
    pub inline_css: bool,
    /// Which part of the Inky stylesheet to use.
    pub framework_css: FrameworkCss,
    /// Theme variables for the stylesheet, such as
    /// `("primary-color", "#F97318")`.
    pub variables: Vec<(String, String)>,
    /// The directory of the custom components.
    pub components_dir: String,
    /// The template is a part of an email: the output gets no `<html>`,
    /// `<head>` or `<body>`, and the rules for a whole email are skipped.
    pub fragment: bool,
    /// Also make a plain text version of the email.
    pub plain_text: bool,
    /// Ids of validation rules to leave out.
    pub disabled_rules: Vec<String>,
    /// Give the CSS of the `<style>` blocks in [`Built::css`], not in the
    /// HTML.
    pub separate_css: bool,
    /// Leave out the rules of the stylesheet for classes that the email
    /// does not use.
    pub trim_css: bool,
}

impl Default for BuildOptions {
    fn default() -> Self {
        let pipeline = PipelineOptions::default();
        let config = Config::default();
        Self {
            columns: config.column_count,
            output_mode: config.output_mode,
            bulletproof_buttons: config.bulletproof_buttons,
            inline_css: pipeline.inline_css,
            framework_css: pipeline.framework_css,
            variables: pipeline.variables,
            components_dir: pipeline.components_dir,
            fragment: pipeline.fragment,
            plain_text: false,
            disabled_rules: Vec::new(),
            separate_css: pipeline.separate_css,
            trim_css: pipeline.trim_css,
        }
    }
}

/// The keys that [`BuildOptions::from_json`] reads.
const KEYS: &[&str] = &[
    "columns",
    "hybrid",
    "bulletproof_buttons",
    "inline_css",
    "framework_css",
    "variables",
    "components_dir",
    "fragment",
    "plain_text",
    "disable_rules",
    "separate_css",
    "trim_css",
];

impl BuildOptions {
    /// A note for each key of a JSON object that is not a build option:
    /// a misspelled option would otherwise change nothing, without a word.
    /// `also` are keys that the caller reads itself, such as `data`.
    pub fn unknown_keys(value: &serde_json::Value, also: &[&str]) -> Vec<String> {
        let known: Vec<&str> = KEYS.iter().chain(also).copied().collect();
        let Ok(fields) = Fields::of(value) else {
            return Vec::new();
        };
        fields
            .unknown(&known)
            .into_iter()
            .map(|key| {
                let nearest = crate::suggest::nearest(key, &known, 2)
                    .map(|name| format!(" Did you mean '{name}'?"))
                    .unwrap_or_default();
                format!("Unknown build option '{key}'.{nearest} It was ignored.")
            })
            .collect()
    }

    /// The options as a JSON object gives them. A key that is not there
    /// keeps its default. The keys: `columns`, `hybrid`,
    /// `bulletproof_buttons`, `inline_css`, `framework_css` (true or
    /// `"full"`, `"components"`, false or `"none"`), `variables` (an object
    /// of name: value), `components_dir`, `fragment`, `plain_text` and
    /// `disable_rules`, `separate_css` and `trim_css`.
    pub fn from_json(value: &serde_json::Value) -> Result<Self, String> {
        let fields = Fields::of(value)?;
        let mut options = Self::default();
        if let Some(columns) = fields.count("columns")? {
            options.columns = columns;
        }
        if fields.flag("hybrid")? == Some(true) {
            options.output_mode = OutputMode::Hybrid;
        }
        if let Some(on) = fields.flag("bulletproof_buttons")? {
            options.bulletproof_buttons = on;
        }
        if let Some(on) = fields.flag("inline_css")? {
            options.inline_css = on;
        }
        if let Some(mode) = framework_css(&fields)? {
            options.framework_css = mode;
        }
        if let Some(variables) = variables(&fields)? {
            options.variables = variables;
        }
        if let Some(dir) = fields.text("components_dir")? {
            options.components_dir = dir;
        }
        if let Some(on) = fields.flag("fragment")? {
            options.fragment = on;
        }
        if let Some(on) = fields.flag("plain_text")? {
            options.plain_text = on;
        }
        if let Some(rules) = fields.list("disable_rules", "rule ids")? {
            options.disabled_rules = rules;
        }
        if let Some(on) = fields.flag("separate_css")? {
            options.separate_css = on;
        }
        if let Some(on) = fields.flag("trim_css")? {
            options.trim_css = on;
        }
        Ok(options)
    }

    /// The part of the options that the component transform reads.
    pub fn config(&self) -> Config {
        Config {
            column_count: self.columns,
            output_mode: self.output_mode,
            bulletproof_buttons: self.bulletproof_buttons,
            ..Config::default()
        }
    }

    /// The part of the options that the pipeline reads.
    pub fn pipeline_options(&self) -> PipelineOptions {
        PipelineOptions {
            inline_css: self.inline_css,
            framework_css: self.framework_css,
            components_dir: self.components_dir.clone(),
            variables: self.variables.clone(),
            fragment: self.fragment,
            separate_css: self.separate_css,
            trim_css: self.trim_css,
        }
    }

    /// The part of the options that validation reads.
    pub fn validate_options(&self) -> ValidateOptions {
        ValidateOptions {
            disabled: self.disabled_rules.clone(),
            fragment: self.fragment,
        }
    }
}

/// Read `framework_css`: the name of a mode, or true (full) or false (none).
fn framework_css(fields: &Fields) -> Result<Option<FrameworkCss>, String> {
    match fields.value("framework_css") {
        None => Ok(None),
        Some(serde_json::Value::Bool(on)) => Ok(Some(FrameworkCss::from(*on))),
        Some(serde_json::Value::String(name)) => name.parse().map(Some),
        Some(_) => {
            Err("framework_css takes true, false, \"full\", \"components\" or \"none\"".to_string())
        }
    }
}

/// Read `variables`: an object in which each value is a string or a number.
fn variables(fields: &Fields) -> Result<Option<Vec<(String, String)>>, String> {
    let map = match fields.value("variables") {
        None => return Ok(None),
        // An empty list is "none", as for the options themselves
        Some(serde_json::Value::Array(list)) if list.is_empty() => return Ok(Some(Vec::new())),
        Some(serde_json::Value::Object(map)) => map,
        Some(_) => return Err("variables takes an object of name: value".to_string()),
    };
    let mut variables = Vec::with_capacity(map.len());
    for (name, value) in map {
        let value = match value {
            serde_json::Value::String(text) => text.clone(),
            serde_json::Value::Number(number) => number.to_string(),
            _ => {
                return Err(format!(
                    "Value of variable '{name}' must be a string or a number"
                ))
            }
        };
        variables.push((name.clone(), value));
    }
    Ok(Some(variables))
}

/// One built template, with everything a caller may want to report or write.
#[derive(Debug)]
#[non_exhaustive]
pub struct Built {
    pub html: String,
    /// The CSS of the `<style>` blocks, when the options ask for it apart
    /// from the HTML (`separate_css`).
    pub css: Option<String>,
    /// The plain text version, when the options ask for one.
    pub plain_text: Option<String>,
    /// What validation found, in the template and in the output. Empty when
    /// the builder does not validate.
    pub diagnostics: Vec<Diagnostic>,
    /// Notes from the pipeline that did not stop the build.
    pub warnings: Vec<String>,
    /// The components the template uses, with counts.
    pub components: Vec<ComponentUse>,
}

/// Builds templates with one set of options.
pub struct Builder {
    pipeline: Pipeline,
    plain_text: bool,
    /// `None`: the build does not validate.
    validate: Option<ValidateOptions>,
}

impl Builder {
    pub fn new(options: &BuildOptions) -> Self {
        Self {
            pipeline: Pipeline::new(options.config(), options.pipeline_options()),
            plain_text: options.plain_text,
            validate: Some(options.validate_options()),
        }
    }

    /// Build only: [`Built::diagnostics`] stays empty.
    pub fn without_validation(mut self) -> Self {
        self.validate = None;
        self
    }

    pub fn config(&self) -> &Config {
        self.pipeline.config()
    }

    /// Build one template from its source.
    ///
    /// `base_path` is the directory that layouts, includes, custom
    /// components and linked stylesheets are looked up in. `None` turns
    /// those lookups off. `data` is merged into the template.
    pub fn build(
        &self,
        html: &str,
        base_path: Option<&Path>,
        data: Option<&serde_json::Value>,
    ) -> Result<Built, PipelineError> {
        match base_path {
            Some(base) => {
                let files = FileIncludeResolver::new(base);
                self.build_with_files(html, Some(&files), data)
            }
            None => self.build_with_files(html, None, data),
        }
    }

    /// Build one template with every file it names read through `files`.
    /// See [`Pipeline::process_with_files`].
    pub fn build_with_files(
        &self,
        html: &str,
        files: Option<&dyn IncludeResolver>,
        data: Option<&serde_json::Value>,
    ) -> Result<Built, PipelineError> {
        let processed = self.pipeline.process_with_files(html, files, data)?;

        let diagnostics = match &self.validate {
            Some(options) => {
                // A layout may hold the container and the preheader, so the
                // rules about the whole email look at the assembled template.
                let mut diagnostics = validate::validate_source_assembled(
                    html,
                    &processed.assembled,
                    self.config(),
                    options,
                );
                diagnostics.extend(validate::validate_output_with(&processed.html, options));
                diagnostics
            }
            None => Vec::new(),
        };

        let plain_text = self
            .plain_text
            .then(|| plaintext::html_to_plain_text(&processed.html));

        Ok(Built {
            components: catalog::usage(html, self.config()),
            html: processed.html,
            css: processed.css,
            plain_text,
            diagnostics,
            warnings: processed.warnings,
        })
    }
}
