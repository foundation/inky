//! `inky build`: build templates and write the results.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use colored::Colorize;

use crate::failure::{Failure, Outcome};
use crate::input::{Input, Inputs};
use crate::project::Project;
use crate::report::{self, FileReport, Reporter};
use crate::util;

/// Where the HTML of one template goes.
enum Dest {
    File(PathBuf),
    Stdout,
}

/// A directory is built into the output directory, or to stdout without
/// one. A single `.inky` file without an output goes next to itself as
/// `.html`. Anything else without an output goes to stdout.
fn destination(input: &Input, dir: Option<&Path>, output: Option<&Path>) -> Dest {
    match (input, dir, output) {
        (Input::File { path, root }, Some(_), Some(out)) => {
            Dest::File(util::to_output_path(path, root, out))
        }
        (_, Some(_), None) => Dest::Stdout,
        (_, None, Some(out)) => Dest::File(out.to_path_buf()),
        (Input::File { path, .. }, None, None)
            if path.extension().and_then(OsStr::to_str) == Some("inky") =>
        {
            Dest::File(path.with_extension("html"))
        }
        _ => Dest::Stdout,
    }
}

pub fn cmd_build(project: &Project, strict: bool, json: bool) -> Outcome {
    let data = project.data_source()?;
    let output = project.output.as_deref();
    let inputs = Inputs::gather(project.input.as_deref(), output)?;
    if inputs.warn_if_empty() {
        return Ok(());
    }
    let dir = inputs.dir.as_deref();
    let to_files = !json
        && inputs
            .items
            .iter()
            .all(|input| matches!(destination(input, dir, output), Dest::File(_)));
    let builder = if to_files {
        project.builder()
    } else {
        project.builder_without_files()
    };

    let mut reporter = Reporter::new(json);
    for input in &inputs.items {
        let label = input.label();
        let built = input.build(&builder, &data).map_err(|e| {
            report::print_failure(&label, &e);
            Failure::Reported
        })?;
        report::print_warnings(&built.warnings);

        // With --json the HTML is in the document: nothing is written.
        let mut written = None;
        if !json {
            match destination(input, dir, output) {
                Dest::File(dest) => {
                    util::write_file(&dest, &built.html)?;
                    if let Some(text) = &built.plain_text {
                        util::write_file(&dest.with_extension("txt"), text)?;
                    }
                    if let Some(css) = &built.css {
                        util::write_file(&dest.with_extension("css"), css)?;
                    }
                    written = Some(dest);
                }
                // Several templates on stdout: say where each one starts
                Dest::Stdout if dir.is_some() => println!("<!-- {} -->\n{}\n", label, built.html),
                Dest::Stdout => print!("{}", built.html),
            }
        }

        // A finding's line and column are in the template.
        reporter.add(FileReport {
            path: label.clone(),
            html: json.then_some(built.html),
            diagnostics: built.diagnostics,
            components: Some(built.components),
        });
        if let (Some(dest), Some(_)) = (written, dir) {
            eprintln!(
                "  {} {} → {}",
                "built".green().bold(),
                label,
                dest.display()
            );
        }
    }

    if dir.is_some() && !json {
        eprintln!(
            "\n{} Transformed {} file(s)",
            "done".green().bold(),
            inputs.items.len()
        );
    }
    let findings = reporter.findings();
    reporter.finish();

    // In strict mode a finding of any kind fails the build.
    if strict && findings > 0 {
        return Err(Failure::Reported);
    }
    Ok(())
}
