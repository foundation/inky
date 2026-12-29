//! What a command tells the user about the templates it worked on: lines
//! for a person on stderr, or one JSON document on stdout with `--json`.

use colored::Colorize;
use inky_core::catalog::ComponentUse;
use inky_core::pipeline::PipelineError;
use inky_core::validate::{Diagnostic, Severity};
use serde::Serialize;

/// What there is to say about one template.
#[derive(Serialize)]
pub struct FileReport {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
    /// The components the template uses, with counts. A tag that is also a
    /// standard HTML element is marked: Inky took it over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<ComponentUse>>,
}

#[derive(Serialize)]
struct Summary {
    files: usize,
    errors: usize,
    warnings: usize,
}

#[derive(Serialize)]
struct JsonOutput<'a> {
    files: &'a [FileReport],
    summary: Summary,
}

/// Collects the reports of a command and counts the findings.
pub struct Reporter {
    json: bool,
    ok_lines: bool,
    /// Kept for the JSON document only.
    files: Vec<FileReport>,
    errors: usize,
    warnings: usize,
}

impl Reporter {
    pub fn new(json: bool) -> Self {
        Self {
            json,
            ok_lines: false,
            files: Vec::new(),
            errors: 0,
            warnings: 0,
        }
    }

    /// Say `ok` for a template without findings. For the commands whose
    /// only answer is the findings.
    pub fn with_ok_lines(mut self) -> Self {
        self.ok_lines = true;
        self
    }

    /// Report one template: print its findings, or keep them for the JSON.
    pub fn add(&mut self, report: FileReport) {
        for diagnostic in &report.diagnostics {
            match diagnostic.severity {
                Severity::Error => self.errors += 1,
                Severity::Warning => self.warnings += 1,
            }
        }
        if self.json {
            self.files.push(report);
            return;
        }
        print_diagnostics(&report.diagnostics, &report.path);
        if self.ok_lines && report.diagnostics.is_empty() {
            eprintln!("  {} {}", "ok".green().bold(), report.path);
        }
    }

    /// Findings with the severity error.
    pub fn errors(&self) -> usize {
        self.errors
    }

    /// All findings: errors and warnings.
    pub fn findings(&self) -> usize {
        self.errors + self.warnings
    }

    /// Print the JSON document, when that is the output.
    pub fn finish(self) {
        if !self.json {
            return;
        }
        let output = JsonOutput {
            files: &self.files,
            summary: Summary {
                files: self.files.len(),
                errors: self.errors,
                warnings: self.warnings,
            },
        };
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    }
}

/// Print pipeline warnings to stderr with a colored `warning:` prefix.
pub fn print_warnings(warnings: &[String]) {
    for w in warnings {
        eprintln!("  {} {}", "warning:".yellow().bold(), w);
    }
}

/// Say that a template did not build: the warnings from before it failed,
/// then the error.
pub fn print_failure(label: &str, error: &PipelineError) {
    print_warnings(&error.warnings);
    eprintln!("{} {}: {}", "error:".red().bold(), label, error);
}

fn severity_label(severity: Severity) -> colored::ColoredString {
    match severity {
        Severity::Warning => "warn".yellow().bold(),
        Severity::Error => "error".red().bold(),
    }
}

/// Print findings in full: the place in the template, and how to fix it.
pub fn print_diagnostics(diagnostics: &[Diagnostic], path: &str) {
    let mut shown: Vec<&str> = Vec::new();
    for d in diagnostics {
        let place = match (d.line, d.column) {
            (Some(line), Some(column)) => format!("{}:{}:{}", path, line, column),
            _ => path.to_string(),
        };
        eprintln!(
            "  {} {} [{}] {}",
            severity_label(d.severity),
            place,
            d.rule,
            d.message
        );
        // Say how to fix it, once for each fix in a file
        if let Some(fix) = d.fix.as_deref() {
            if !shown.contains(&fix) {
                shown.push(fix);
                eprintln!("       {} {}", "fix:".dimmed(), fix.dimmed());
            }
        }
    }
}

/// Print findings on one line each, for the commands that rebuild on every
/// save: `watch` and `serve`.
pub fn print_diagnostics_brief(diagnostics: &[Diagnostic], name: &str) {
    for d in diagnostics {
        eprintln!(
            "  {} {} [{}] {}",
            severity_label(d.severity),
            name,
            d.rule,
            d.message
        );
    }
}
