//! The `inky` command. This file is the command line itself: the commands,
//! their flags, and which function runs each one. A command returns an
//! [`Outcome`]; only `main` decides the exit code.

mod build;
mod failure;
mod init;
mod input;
mod list;
mod migrate;
mod project;
mod report;
mod serve;
mod templates;
pub mod util;
mod validate;
mod watch;
mod watcher;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use colored::Colorize;

use failure::{Failure, Outcome};
use project::{BuildFlags, Project};

#[derive(Parser)]
#[command(name = "inky")]
#[command(about = "Inky — transform email templates into email-safe HTML")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Transform Inky HTML into email-safe table markup
    Build {
        /// Input file or directory (reads from stdin if omitted)
        input: Option<PathBuf>,

        /// Output file or directory (writes to stdout if omitted)
        #[arg(short, long)]
        output: Option<PathBuf>,

        #[command(flatten)]
        flags: BuildFlags,

        /// Also generate a plain text version (.txt) alongside each HTML file
        #[arg(long)]
        plain_text: bool,

        /// Exit with non-zero code if validation finds any warnings or errors
        #[arg(long)]
        strict: bool,

        /// Output results as JSON (for machine consumption)
        #[arg(long)]
        json: bool,
    },

    /// Validate Inky templates for common issues
    Validate {
        /// Input file or directory (reads from stdin if omitted)
        input: Option<PathBuf>,

        /// Output results as JSON (for machine consumption)
        #[arg(long)]
        json: bool,

        /// Exit with non-zero code on warnings too (by default only errors fail)
        #[arg(long)]
        strict: bool,

        /// Turn a validation rule off (repeat, or separate ids with commas; see `inky rules`)
        #[arg(long, value_name = "RULE", value_delimiter = ',')]
        disable: Vec<String>,

        /// The template is a part of an email: skip the rules for a whole email
        #[arg(long)]
        fragment: bool,
    },

    /// List the Inky components: what each is for, its attributes and an example
    Components {
        /// Show one component only
        tag: Option<String>,

        /// Output as JSON (for machine consumption)
        #[arg(long)]
        json: bool,

        /// Write the list for a program: json, or a file that gives an editor completion (html-data for VS Code, web-types for PhpStorm and WebStorm)
        #[arg(long, value_enum, conflicts_with = "json")]
        format: Option<list::ComponentFormat>,
    },

    /// List the validation rules: what each checks and how to fix it
    Rules {
        /// Show one rule only
        rule: Option<String>,

        /// Output as JSON (for machine consumption)
        #[arg(long)]
        json: bool,
    },

    /// List the variables of the stylesheet: what `--var` can set
    Variables {
        /// Show one variable only
        name: Option<String>,

        /// Output as JSON (for machine consumption)
        #[arg(long)]
        json: bool,
    },

    /// Migrate v1 Inky syntax to v2
    Migrate {
        /// Input file or directory
        input: PathBuf,

        /// Output file or directory (writes to stdout if omitted)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Rewrite files in-place
        #[arg(long)]
        in_place: bool,
    },

    /// Scaffold a new Inky email project
    Init {
        /// Project directory name (creates in current directory if omitted)
        name: Option<String>,
    },

    /// Watch for changes and rebuild automatically
    Watch {
        /// Input directory to watch
        input: Option<PathBuf>,

        /// Output directory
        #[arg(short, long)]
        output: Option<PathBuf>,

        #[command(flatten)]
        flags: BuildFlags,

        /// Also generate a plain text version (.txt) alongside each HTML file
        #[arg(long)]
        plain_text: bool,
    },

    /// Start a live preview dev server
    Serve {
        /// Input directory containing templates
        input: Option<PathBuf>,

        /// Port to serve on (default: 3000)
        #[arg(short, long, default_value_t = 3000)]
        port: u16,

        /// Host address to bind (use 0.0.0.0 to expose on your network)
        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        #[command(flatten)]
        flags: BuildFlags,
    },

    /// Check templates for common spam triggers
    SpamCheck {
        /// Input file or directory (reads from stdin if omitted)
        input: Option<PathBuf>,

        /// Output results as JSON (for machine consumption)
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Message(message)) => {
            eprintln!("{} {}", "error:".red().bold(), message);
            ExitCode::FAILURE
        }
        Err(Failure::Reported) => ExitCode::FAILURE,
    }
}

fn run(command: Commands) -> Outcome {
    match command {
        Commands::Build {
            input,
            output,
            flags,
            plain_text,
            strict,
            json,
        } => {
            let mut project = Project::load(input, output)?;
            project.apply(flags)?;
            project.options.plain_text |= plain_text;
            build::cmd_build(&project, strict, json)
        }
        Commands::Validate {
            input,
            json,
            strict,
            disable,
            fragment,
        } => validate::cmd_validate(input, json, strict, disable, fragment),
        Commands::Rules { rule, json } => list::cmd_rules(rule, json),
        Commands::Variables { name, json } => list::cmd_variables(name, json),
        Commands::Components { tag, json, format } => {
            let format = format.or(json.then_some(list::ComponentFormat::Json));
            list::cmd_components(tag, format)
        }
        Commands::Migrate {
            input,
            output,
            in_place,
        } => migrate::cmd_migrate(input, output, in_place),
        Commands::Init { name } => init::cmd_init(name),
        Commands::Watch {
            input,
            output,
            flags,
            plain_text,
        } => {
            let mut project = Project::load(input, output)?;
            project.apply(flags)?;
            project.options.plain_text |= plain_text;
            watch::cmd_watch(project)
        }
        Commands::Serve {
            input,
            port,
            host,
            flags,
        } => {
            let mut project = Project::load(input, None)?;
            project.apply(flags)?;
            // The dev server serves HTML only.
            project.options.plain_text = false;
            serve::cmd_serve(project, host, port)
        }
        Commands::SpamCheck { input, json } => validate::cmd_spam_check(input, json),
    }
}
