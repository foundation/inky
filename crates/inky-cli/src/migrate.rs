//! `inky migrate`: rewrite v1 syntax as v2.

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use inky_core::migrate;

use crate::failure::Outcome;
use crate::util;

pub fn cmd_migrate(input: PathBuf, output: Option<PathBuf>, in_place: bool) -> Outcome {
    if input.is_dir() {
        migrate_directory(&input, output.as_deref(), in_place);
        Ok(())
    } else {
        migrate_file(&input, output.as_deref(), in_place)
    }
}

fn migrate_file(input: &Path, output: Option<&Path>, in_place: bool) -> Outcome {
    let html = fs::read_to_string(input)
        .map_err(|e| format!("Failed to read {}: {}", input.display(), e))?;

    let result = migrate::migrate(&html);
    print_notes(&result.notes, input);

    if result.changes.is_empty() {
        eprintln!(
            "  {} {} (no changes needed)",
            "ok".green().bold(),
            input.display()
        );
        return Ok(());
    }

    // Report changes
    for change in &result.changes {
        eprintln!(
            "  {} {} {}",
            "migrated".cyan().bold(),
            input.display(),
            change.description
        );
    }

    // Write output
    if in_place {
        fs::write(input, &result.html)
            .map_err(|e| format!("Failed to write {}: {}", input.display(), e))?;
        eprintln!("  {} {}", "wrote".green().bold(), input.display());
    } else if let Some(out) = output {
        util::write_file(out, &result.html)?;
        eprintln!(
            "  {} {} → {}",
            "wrote".green().bold(),
            input.display(),
            out.display()
        );
    } else {
        // stdout
        print!("{}", result.html);
    }
    Ok(())
}

/// Print what migrate left for the author to look at.
fn print_notes(notes: &[String], file: &Path) {
    for note in notes {
        eprintln!("  {} {} {}", "note".yellow().bold(), file.display(), note);
    }
}

fn migrate_directory(input: &Path, output: Option<&Path>, in_place: bool) {
    let files = find_template_files(input);

    if files.is_empty() {
        eprintln!(
            "{} No .inky or .html files found in {}",
            "warning:".yellow().bold(),
            input.display()
        );
        return;
    }

    let mut total_changes = 0;

    for file in &files {
        let html = fs::read_to_string(file).unwrap_or_else(|e| {
            eprintln!(
                "{} Failed to read {}: {}",
                "error:".red().bold(),
                file.display(),
                e
            );
            String::new()
        });

        if html.is_empty() {
            continue;
        }

        let result = migrate::migrate(&html);
        print_notes(&result.notes, file);

        if result.changes.is_empty() {
            continue;
        }

        total_changes += result.changes.len();

        for change in &result.changes {
            eprintln!(
                "  {} {} {}",
                "migrated".cyan().bold(),
                file.display(),
                change.description
            );
        }

        if in_place {
            fs::write(file, &result.html).unwrap_or_else(|e| {
                eprintln!(
                    "{} Failed to write {}: {}",
                    "error:".red().bold(),
                    file.display(),
                    e
                );
            });
        } else if let Some(out_dir) = output {
            let relative = file.strip_prefix(input).unwrap_or(file);
            if let Err(message) = util::write_file(&out_dir.join(relative), &result.html) {
                eprintln!("{} {}", "error:".red().bold(), message);
            }
        } else {
            // stdout — separate files with a comment
            println!("<!-- {} -->\n{}\n", file.display(), result.html);
        }
    }

    if total_changes > 0 {
        eprintln!(
            "\n  {} Migrated {} change(s) across {} file(s)",
            "done".green().bold(),
            total_changes,
            files.len()
        );
    } else {
        eprintln!(
            "\n  {} All files already use v2 syntax",
            "done".green().bold()
        );
    }
}

fn find_template_files(dir: &Path) -> Vec<PathBuf> {
    crate::util::find_files(dir, crate::util::TEMPLATE_EXTENSIONS)
}
