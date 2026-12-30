//! `inky validate` and `inky spam-check`: build templates and say what is
//! wrong with them. Nothing is written.

use std::path::PathBuf;

use inky_core::build::{BuildOptions, Builder};

use crate::failure::{Failure, Outcome};
use crate::input::Inputs;
use crate::project::{BuildFlags, Project};
use crate::report::{self, FileReport, Reporter};
use crate::templates::DataSource;

pub fn cmd_validate(
    input: Option<PathBuf>,
    json: bool,
    strict: bool,
    disable: Vec<String>,
    fragment: bool,
) -> Outcome {
    let mut project = Project::load(input.clone(), None)?;
    project.apply(BuildFlags {
        disable,
        fragment,
        ..BuildFlags::default()
    })?;
    project.options.plain_text = false;
    let data = project.data_source()?;
    let builder = project.builder_without_files();

    // `inky validate <project>` checks the project's `src`. Without a path
    // the template is on stdin, also inside a project.
    let target = input.map(|input| project.input.clone().unwrap_or(input));
    let inputs = Inputs::gather(target.as_deref(), None)?;
    if inputs.warn_if_empty() {
        return Ok(());
    }

    let mut reporter = Reporter::new(json).with_ok_lines();
    let mut failed = false;
    for input in &inputs.items {
        let label = input.label();
        match input.build(&builder, &data) {
            Ok(built) => {
                report::print_warnings(&built.warnings);
                reporter.add(FileReport {
                    path: label,
                    html: None,
                    diagnostics: built.diagnostics,
                    components: Some(built.components),
                });
            }
            // A template that does not build fails the command, and the
            // templates after it are still checked.
            Err(e) => {
                failed = true;
                report::print_failure(&label, &e);
            }
        }
    }

    if !json {
        eprintln!("\n  Validated {} file(s)", inputs.items.len());
    }
    // An error always fails. In strict mode a warning does too.
    let failed = failed || reporter.errors() > 0 || (strict && reporter.findings() > 0);
    reporter.finish();
    if failed {
        return Err(Failure::Reported);
    }
    Ok(())
}

pub fn cmd_spam_check(input: Option<PathBuf>, json: bool) -> Outcome {
    // The spam rules look at the built email only.
    let builder = Builder::new(&BuildOptions::default()).without_validation();
    let inputs = Inputs::gather(input.as_deref(), None)?;
    if inputs.warn_if_empty() {
        return Ok(());
    }

    let mut reporter = Reporter::new(json).with_ok_lines();
    for input in &inputs.items {
        let label = input.label();
        let built = input.build(&builder, &DataSource::None).map_err(|e| {
            report::print_failure(&label, &e);
            Failure::Reported
        })?;
        report::print_warnings(&built.warnings);
        reporter.add(FileReport {
            path: label,
            html: None,
            diagnostics: inky_core::validate::validate_spam(&built.html),
            components: None,
        });
    }

    let findings = reporter.findings();
    reporter.finish();
    if findings > 0 {
        return Err(Failure::Reported);
    }
    Ok(())
}
