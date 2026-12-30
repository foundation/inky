//! `inky watch`: build a directory, then build again what changes.

use std::path::{Path, PathBuf};

use colored::Colorize;
use inky_core::build::Builder;
use inky_core::pipeline::PipelineError;
use inky_core::InkyError;

use crate::failure::Outcome;
use crate::project::Project;
use crate::report;
use crate::templates::{self, DataSource};
use crate::util;
use crate::watcher::{self, Watcher};

pub fn cmd_watch(project: Project) -> Outcome {
    let mut data = project.data_source()?;
    let input = project.input.clone().ok_or(
        "No input directory specified. Use `inky watch <dir>` or set \"src\" in inky.config.json",
    )?;
    let output = project.output.clone().ok_or(
        "No output directory specified. Use `-o <dir>` or set \"dist\" in inky.config.json",
    )?;
    if !input.is_dir() {
        return Err(format!("Input path '{}' is not a directory", input.display()).into());
    }

    // Canonicalize input so it matches notify's absolute event paths
    let input = std::fs::canonicalize(&input).unwrap_or(input);
    // Ensure output dir exists, then canonicalize
    std::fs::create_dir_all(&output).ok();
    let output = std::fs::canonicalize(&output).unwrap_or(output);

    let builder = project.builder();

    eprintln!(
        "  {} {} → {}",
        "watching".cyan().bold(),
        input.display(),
        output.display()
    );
    build_all(&input, &output, &builder, &data);
    eprintln!("  press {} to stop\n", "Ctrl+C".bold());

    let watcher = Watcher::start(&input, project.data.as_deref(), Some(&output))?;
    let reason = watcher.run(|changes| {
        let mut rebuild_all = changes.rescan;
        if changes.data {
            eprintln!("  [{}] data file changed, reloading...", current_time());
            rebuild_all |= watcher::reload_data(&mut data, project.data.as_deref());
        }
        // A file that went away, or a partial outside the input directory,
        // can change any template.
        let own = |file: &PathBuf| file.exists() && file.starts_with(&input);
        if rebuild_all || !changes.files.iter().all(own) {
            eprintln!(
                "  [{}] include or file changed, rebuilding all...",
                current_time()
            );
            build_all(&input, &output, &builder, &data);
        } else {
            for file in &changes.files {
                build_one("rebuilt", file, &input, &output, &builder, &data);
            }
        }
    });
    Err(reason.into())
}

fn current_time() -> String {
    let now = std::time::SystemTime::now();
    let duration = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    let hours = (secs / 3600) % 24;
    let minutes = (secs / 60) % 60;
    let seconds = secs % 60;

    // UTC: the time only tells one rebuild from the next.
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

fn build_all(input: &Path, output: &Path, builder: &Builder, data: &DataSource) {
    let files = templates::find(input, Some(output));

    if files.is_empty() {
        eprintln!(
            "  {} no template files found in {}",
            "warning:".yellow().bold(),
            input.display()
        );
        return;
    }

    let built = files
        .iter()
        .filter(|file| build_one("built", file, input, output, builder, data))
        .count();
    eprintln!("  {} built {} file(s)\n", "done".green().bold(), built);
}

/// Build one template and say how it went. A template that fails keeps the
/// output of its last good build. True when it was built.
fn build_one(
    verb: &str,
    file: &Path,
    input: &Path,
    output: &Path,
    builder: &Builder,
    data: &DataSource,
) -> bool {
    let result = build_and_write(builder, file, input, output, data);
    let timestamp = current_time();
    match result {
        Ok(dest) => {
            eprintln!(
                "  [{}] {} {} → {}",
                timestamp,
                verb.green().bold(),
                file.display(),
                dest.display()
            );
            true
        }
        Err(e) => {
            report::print_warnings(&e.warnings);
            eprintln!(
                "  [{}] {} {}: {}",
                timestamp,
                "error:".red().bold(),
                file.display(),
                e
            );
            false
        }
    }
}

fn build_and_write(
    builder: &Builder,
    file: &Path,
    input_dir: &Path,
    output_dir: &Path,
    data: &DataSource,
) -> Result<PathBuf, PipelineError> {
    let built = templates::build_file(builder, file, input_dir, data)?;
    report::print_warnings(&built.warnings);
    report::print_diagnostics_brief(&built.diagnostics, &file.display().to_string());

    let io = |message: String| PipelineError::new(InkyError::Io(message), Vec::new());
    let dest = util::to_output_path(file, input_dir, output_dir);
    util::write_file(&dest, &built.html).map_err(io)?;
    if let Some(text) = &built.plain_text {
        util::write_file(&dest.with_extension("txt"), text).map_err(io)?;
    }
    if let Some(css) = &built.css {
        util::write_file(&dest.with_extension("css"), css).map_err(io)?;
    }
    Ok(dest)
}
