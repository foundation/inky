mod build;
mod builder;
mod config;
mod init;
mod migrate;
mod serve;
pub mod util;
mod watch;

use builder::{Builder, DataSource};
use clap::{Parser, Subcommand};
use colored::Colorize;
use inky_core::catalog::{self, ComponentUse};
use inky_core::pipeline::FrameworkCss;
use inky_core::validate::{self, Diagnostic, Severity, ValidateOptions};
use inky_core::{Config, OutputMode};
use serde::Serialize;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process;

#[derive(Serialize)]
struct JsonFileResult {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    html: Option<String>,
    diagnostics: Vec<Diagnostic>,
    /// The components the template uses, with counts. A tag that is also a
    /// standard HTML element is marked: Inky took it over.
    #[serde(skip_serializing_if = "Option::is_none")]
    components: Option<Vec<ComponentUse>>,
}

#[derive(Serialize)]
struct JsonSummary {
    files: usize,
    errors: usize,
    warnings: usize,
}

#[derive(Serialize)]
struct JsonOutput {
    files: Vec<JsonFileResult>,
    summary: JsonSummary,
}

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

        /// Number of columns in the grid (default: 12)
        #[arg(long)]
        columns: Option<u32>,

        /// Skip CSS inlining (inlining is on by default)
        #[arg(long)]
        no_inline_css: bool,

        /// Skip injecting framework CSS (Inky styles are included by default)
        #[arg(long)]
        no_framework_css: bool,

        /// Use only the styles of the grid and the components: no typography
        /// and no page styles, so text keeps the look of the email around it
        #[arg(long, conflicts_with = "no_framework_css")]
        components_css: bool,

        /// Set a theme variable of the stylesheet (repeat for more)
        #[arg(long = "var", value_name = "NAME=VALUE")]
        vars: Vec<String>,

        /// Exit with non-zero code if validation finds any warnings or errors
        #[arg(long)]
        strict: bool,

        /// JSON file or directory for template merge data (file = global, directory = per-template)
        #[arg(long)]
        data: Option<PathBuf>,

        /// Use hybrid output mode (div + MSO ghost tables instead of pure tables)
        #[arg(long)]
        hybrid: bool,

        /// Also generate a plain text version (.txt) alongside each HTML file
        #[arg(long)]
        plain_text: bool,

        /// Generate VML bulletproof buttons for Outlook
        #[arg(long)]
        bulletproof_buttons: bool,

        /// Output results as JSON (for machine consumption)
        #[arg(long)]
        json: bool,

        /// Turn a validation rule off (repeat, or separate ids with commas; see `inky rules`)
        #[arg(long, value_name = "RULE", value_delimiter = ',')]
        disable: Vec<String>,

        /// The template is a part of an email: the output gets no <html>,
        /// <head> or <body>, and the rules for a whole email are skipped
        #[arg(long)]
        fragment: bool,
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
    },

    /// List the validation rules: what each checks and how to fix it
    Rules {
        /// Show one rule only
        rule: Option<String>,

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

        /// Number of columns in the grid (default: 12)
        #[arg(long)]
        columns: Option<u32>,

        /// Skip CSS inlining
        #[arg(long)]
        no_inline_css: bool,

        /// Skip injecting framework CSS
        #[arg(long)]
        no_framework_css: bool,

        /// JSON file or directory for template merge data (file = global, directory = per-template)
        #[arg(long)]
        data: Option<PathBuf>,

        /// Use hybrid output mode (div + MSO ghost tables instead of pure tables)
        #[arg(long)]
        hybrid: bool,

        /// Also generate a plain text version (.txt) alongside each HTML file
        #[arg(long)]
        plain_text: bool,

        /// Generate VML bulletproof buttons for Outlook
        #[arg(long)]
        bulletproof_buttons: bool,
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

        /// Number of columns in the grid (default: 12)
        #[arg(long)]
        columns: Option<u32>,

        /// Skip CSS inlining
        #[arg(long)]
        no_inline_css: bool,

        /// Skip injecting framework CSS
        #[arg(long)]
        no_framework_css: bool,

        /// JSON file or directory for template merge data (file = global, directory = per-template)
        #[arg(long)]
        data: Option<PathBuf>,

        /// Use hybrid output mode (div + MSO ghost tables instead of pure tables)
        #[arg(long)]
        hybrid: bool,

        /// Generate VML bulletproof buttons for Outlook
        #[arg(long)]
        bulletproof_buttons: bool,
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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Build {
            input,
            output,
            columns,
            no_inline_css,
            no_framework_css,
            components_css,
            vars,
            strict,
            data,
            hybrid,
            plain_text,
            bulletproof_buttons,
            json,
            disable,
            fragment,
        } => {
            let cfg = resolve_config(input, output, columns);
            let validate = cfg.validate_options(disable, fragment);
            let (framework_css, variables) = cfg.css(no_framework_css, components_css, vars);
            let output_mode = cfg.output_mode(hybrid);
            let columns = cfg.columns;
            let bp = bulletproof_buttons || cfg.bulletproof_buttons;
            let pt = plain_text || cfg.plain_text;
            let data_path = data.or(cfg.data);
            let data_source = resolve_data_source(data_path.as_deref());
            let build_ctx = build::BuildContext {
                inline_css: !no_inline_css,
                framework_css,
                variables,
                components_dir: cfg.components,
                output_mode,
                columns,
                bulletproof_buttons: bp,
                plain_text: pt,
                json,
                validate,
            };
            cmd_build(cfg.input, cfg.output, strict, &build_ctx, &data_source)
        }
        Commands::Validate {
            input,
            json,
            strict,
            disable,
            fragment,
        } => cmd_validate(input, json, strict, disable, fragment),
        Commands::Rules { rule, json } => cmd_rules(rule, json),
        Commands::Components { tag, json } => cmd_components(tag, json),
        Commands::Migrate {
            input,
            output,
            in_place,
        } => migrate::cmd_migrate(input, output, in_place),
        Commands::Init { name } => init::cmd_init(name),
        Commands::Watch {
            input,
            output,
            columns,
            no_inline_css,
            no_framework_css,
            data,
            hybrid,
            plain_text,
            bulletproof_buttons,
        } => {
            let cfg = resolve_config(input, output, columns);
            let output_mode = cfg.output_mode(hybrid);
            let columns = cfg.columns;
            let bp = bulletproof_buttons || cfg.bulletproof_buttons;
            let pt = plain_text || cfg.plain_text;
            let cfg_validate = cfg.validate_options(Vec::new(), false);
            let (framework_css, variables) = cfg.css(no_framework_css, false, Vec::new());
            let data_path = data.or(cfg.data);
            let data_source = resolve_data_source(data_path.as_deref());
            let input = cfg.input.unwrap_or_else(|| {
                eprintln!("{} No input directory specified. Use `inky watch <dir>` or set \"src\" in inky.config.json", "error:".red().bold());
                process::exit(1);
            });
            let output = cfg.output.unwrap_or_else(|| {
                eprintln!("{} No output directory specified. Use `-o <dir>` or set \"dist\" in inky.config.json", "error:".red().bold());
                process::exit(1);
            });
            let watch_ctx = build::BuildContext {
                inline_css: !no_inline_css,
                framework_css,
                variables,
                components_dir: cfg.components,
                output_mode,
                columns,
                bulletproof_buttons: bp,
                plain_text: pt,
                json: false,
                validate: cfg_validate,
            };
            watch::cmd_watch(input, output, watch_ctx, data_path, data_source)
        }
        Commands::Serve {
            input,
            port,
            host,
            columns,
            no_inline_css,
            no_framework_css,
            data,
            hybrid,
            bulletproof_buttons,
        } => {
            let cfg = resolve_config(input, None, columns);
            let output_mode = cfg.output_mode(hybrid);
            let columns = cfg.columns;
            let bp = bulletproof_buttons || cfg.bulletproof_buttons;
            let cfg_validate = cfg.validate_options(Vec::new(), false);
            let (framework_css, variables) = cfg.css(no_framework_css, false, Vec::new());
            let data_path = data.or(cfg.data);
            let data_source = resolve_data_source(data_path.as_deref());
            let input = cfg.input.unwrap_or_else(|| {
                eprintln!("{} No input directory specified. Use `inky serve <dir>` or set \"src\" in inky.config.json", "error:".red().bold());
                process::exit(1);
            });
            let serve_ctx = build::BuildContext {
                inline_css: !no_inline_css,
                framework_css,
                variables,
                components_dir: cfg.components,
                output_mode,
                columns,
                bulletproof_buttons: bp,
                plain_text: false,
                json: false,
                validate: cfg_validate,
            };
            serve::cmd_serve(input, serve_ctx, data_path, data_source, host, port)
        }
        Commands::SpamCheck { input, json } => cmd_spam_check(input, json),
    }
}

/// Find the project config by checking (in order):
/// 1. The input path itself (if it's a directory with inky.config.json)
/// 2. Searching upward from the input path
/// 3. Searching upward from cwd
fn find_project_config(input: Option<&Path>) -> Option<(config::ProjectConfig, PathBuf)> {
    // If an input path was given, check it and its ancestors first
    if let Some(path) = input {
        let dir = if path.is_dir() {
            path.to_path_buf()
        } else {
            path.parent().unwrap_or(path).to_path_buf()
        };
        if let Some(cfg) = config::load_config(&dir) {
            return Some(cfg);
        }
    }

    // Fall back to searching from cwd
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    config::load_config(&cwd)
}

/// Resolve CLI arguments with fallbacks from inky.config.json.
/// Resolved configuration from CLI args + inky.config.json.
struct ResolvedConfig {
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    columns: u32,
    components: Option<String>,
    data: Option<PathBuf>,
    hybrid: bool,
    plain_text: bool,
    bulletproof_buttons: bool,
    disable_rules: Vec<String>,
    fragment: bool,
    framework_css: Option<String>,
    variables: Vec<(String, String)>,
}

impl ResolvedConfig {
    /// Merge the CLI's stylesheet flags with the config file values: which
    /// part of the Inky stylesheet to use, and the theme variables (config
    /// first, then `--var`, so a flag wins).
    fn css(
        &self,
        no_framework_css: bool,
        components_css: bool,
        vars: Vec<String>,
    ) -> (FrameworkCss, Vec<(String, String)>) {
        let mode = if no_framework_css {
            FrameworkCss::None
        } else if components_css {
            FrameworkCss::Components
        } else {
            match self.framework_css.as_deref().map(str::parse) {
                Some(Ok(mode)) => mode,
                Some(Err(message)) => {
                    eprintln!("{} inky.config.json: {}", "error:".red().bold(), message);
                    process::exit(1);
                }
                None => FrameworkCss::Full,
            }
        };
        let mut variables = self.variables.clone();
        for var in vars {
            match var.split_once('=') {
                Some((name, value)) => variables.push((
                    name.trim().trim_start_matches('$').to_string(),
                    value.to_string(),
                )),
                None => {
                    eprintln!(
                        "{} --var takes NAME=VALUE, for example --var primary-color=#F97318 (got '{}')",
                        "error:".red().bold(),
                        var
                    );
                    process::exit(1);
                }
            }
        }
        if let Err(e) = inky_core::scss::variables_scss(&variables) {
            eprintln!("{} {}", "error:".red().bold(), e);
            process::exit(1);
        }
        (mode, variables)
    }

    /// Merge the CLI's validation flags with the config file values.
    /// An unknown rule id is reported and stops the command: a typo must
    /// not silently leave a rule on.
    fn validate_options(&self, cli_disable: Vec<String>, cli_fragment: bool) -> ValidateOptions {
        let mut disabled = self.disable_rules.clone();
        disabled.extend(cli_disable);
        for id in &disabled {
            if validate::rule(id).is_none() {
                eprintln!(
                    "{} Unknown validation rule '{}'. Run `inky rules` for the list",
                    "error:".red().bold(),
                    id
                );
                process::exit(1);
            }
        }
        ValidateOptions {
            disabled,
            fragment: cli_fragment || self.fragment,
        }
    }

    /// Merge a CLI --hybrid flag with the config file value.
    fn output_mode(&self, cli_hybrid: bool) -> OutputMode {
        if cli_hybrid || self.hybrid {
            OutputMode::Hybrid
        } else {
            OutputMode::Table
        }
    }
}

/// CLI flags take priority over config file values.
///
/// When the input points to a project directory (containing inky.config.json),
/// the config's `src` and `dist` are resolved relative to that directory.
fn resolve_config(
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    columns: Option<u32>,
) -> ResolvedConfig {
    let project_config = find_project_config(input.as_deref());

    let (
        cfg_src,
        cfg_dist,
        cfg_columns,
        cfg_components,
        cfg_data,
        cfg_hybrid,
        cfg_plain_text,
        cfg_bulletproof,
        cfg_disable_rules,
        cfg_fragment,
        cfg_framework_css,
        cfg_variables,
    ) = match &project_config {
        Some((cfg, base_dir)) => (
            cfg.src.as_ref().map(|s| base_dir.join(s)),
            cfg.dist.as_ref().map(|d| base_dir.join(d)),
            cfg.columns,
            cfg.components.as_ref().map(|c| {
                let p = base_dir.join(c);
                std::fs::canonicalize(&p)
                    .unwrap_or(p)
                    .to_string_lossy()
                    .to_string()
            }),
            cfg.data.as_ref().map(|d| base_dir.join(d)),
            cfg.hybrid.unwrap_or(false),
            cfg.plain_text.unwrap_or(false),
            cfg.bulletproof_buttons.unwrap_or(false),
            cfg.disable_rules.clone().unwrap_or_default(),
            cfg.fragment.unwrap_or(false),
            cfg.framework_css.clone(),
            cfg.variables
                .clone()
                .unwrap_or_default()
                .into_iter()
                .collect::<Vec<_>>(),
        ),
        None => (
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
            Vec::new(),
            false,
            None,
            Vec::new(),
        ),
    };

    // If input points to a project root (has config), use config's src
    // If input points to a specific file/dir, use it directly
    let input = if let (Some(ref path), Some((_, ref base_dir))) = (&input, &project_config) {
        if path == base_dir.as_path() {
            cfg_src
        } else {
            input
        }
    } else {
        input.or(cfg_src)
    };

    ResolvedConfig {
        input,
        output: output.or(cfg_dist),
        columns: columns.or(cfg_columns).unwrap_or(12),
        components: cfg_components,
        data: cfg_data,
        hybrid: cfg_hybrid,
        plain_text: cfg_plain_text,
        bulletproof_buttons: cfg_bulletproof,
        disable_rules: cfg_disable_rules,
        fragment: cfg_fragment,
        framework_css: cfg_framework_css,
        variables: cfg_variables,
    }
}

/// Detect whether a data path is a file or directory and return the appropriate source.
fn resolve_data_source(path: Option<&Path>) -> DataSource {
    let Some(path) = path else {
        return DataSource::None;
    };
    if path.is_dir() {
        DataSource::Directory(path.to_path_buf())
    } else if path.is_file() {
        match load_merge_data(Some(path)) {
            Some(data) => DataSource::File(data),
            std::option::Option::None => DataSource::None,
        }
    } else {
        eprintln!(
            "{} Data path '{}' does not exist",
            "error:".red().bold(),
            path.display()
        );
        process::exit(1);
    }
}

/// Load and parse a JSON data file for template merging.
fn load_merge_data(path: Option<&Path>) -> Option<serde_json::Value> {
    let path = path?;
    let content = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!(
            "{} Failed to read data file {}: {}",
            "error:".red().bold(),
            path.display(),
            e
        );
        process::exit(1);
    });
    let data: serde_json::Value = serde_json::from_str(&content).unwrap_or_else(|e| {
        eprintln!(
            "{} Failed to parse data file {}: {}",
            "error:".red().bold(),
            path.display(),
            e
        );
        process::exit(1);
    });
    Some(data)
}

/// Print pipeline warnings to stderr with a colored `warning:` prefix.
fn print_warnings(warnings: &[String]) {
    for w in warnings {
        eprintln!("  {} {}", "warning:".yellow().bold(), w);
    }
}

fn cmd_build(
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    strict: bool,
    build_ctx: &build::BuildContext,
    data_source: &DataSource,
) {
    let json = build_ctx.json;
    let config = Config {
        column_count: build_ctx.columns,
        output_mode: build_ctx.output_mode,
        bulletproof_buttons: build_ctx.bulletproof_buttons,
        ..Config::default()
    };
    let builder = Builder::new(config, build_ctx.pipeline_options(), build_ctx.plain_text)
        .with_validate_options(build_ctx.validate.clone());

    let has_warnings = match input {
        Some(path) => {
            if path.is_dir() {
                build_directory(&path, output.as_deref(), build_ctx, &builder, data_source)
            } else {
                let input_dir = path.parent().unwrap_or(Path::new("."));
                match builder.build_file(&path, input_dir, data_source) {
                    Ok(built) => {
                        print_warnings(&built.warnings);
                        if json {
                            let has_warnings = !built.diagnostics.is_empty();
                            let results = vec![JsonFileResult {
                                path: path.display().to_string(),
                                html: Some(built.html),
                                diagnostics: built.diagnostics,
                                components: Some(built.components),
                            }];
                            print_json_output(&results);
                            has_warnings
                        } else {
                            print_diagnostics(&built.diagnostics, &path.display().to_string());
                            let has_warnings = !built.diagnostics.is_empty();
                            // If no output specified and input is .inky, write to .html
                            let out = output.clone().or_else(|| {
                                if path.extension().and_then(OsStr::to_str) == Some("inky") {
                                    Some(path.with_extension("html"))
                                } else {
                                    None
                                }
                            });
                            write_output(&built.html, out.as_deref());
                            if let (Some(txt), Some(ref out_path)) = (&built.plain_text, &out) {
                                let txt_path = out_path.with_extension("txt");
                                write_output(txt, Some(&txt_path));
                            }
                            has_warnings
                        }
                    }
                    Err(e) => {
                        print_warnings(&e.warnings);
                        eprintln!("{} {}: {}", "error:".red().bold(), path.display(), e);
                        process::exit(1);
                    }
                }
            }
        }
        None => {
            // Read from stdin — use cwd as base for resolving CSS files
            let html = read_stdin();
            let cwd = std::env::current_dir().ok();
            let global_data = match data_source {
                DataSource::File(ref d) => Some(d),
                _ => None,
            };
            match builder.build_source(&html, cwd.as_deref(), global_data) {
                Ok(built) => {
                    print_warnings(&built.warnings);
                    if json {
                        let has_warnings = !built.diagnostics.is_empty();
                        let results = vec![JsonFileResult {
                            path: "stdin".to_string(),
                            html: Some(built.html),
                            diagnostics: built.diagnostics,
                            components: Some(built.components),
                        }];
                        print_json_output(&results);
                        has_warnings
                    } else {
                        print_diagnostics(&built.diagnostics, "stdin");
                        let has_warnings = !built.diagnostics.is_empty();
                        write_output(&built.html, output.as_deref());
                        has_warnings
                    }
                }
                Err(e) => {
                    print_warnings(&e.warnings);
                    eprintln!("{} stdin: {}", "error:".red().bold(), e);
                    process::exit(1);
                }
            }
        }
    };

    if strict && has_warnings {
        process::exit(1);
    }
}

/// Print JSON output for file results with summary.
fn print_json_output(results: &[JsonFileResult]) {
    let mut errors = 0;
    let mut warnings = 0;
    for r in results {
        for d in &r.diagnostics {
            match d.severity {
                Severity::Warning => warnings += 1,
                Severity::Error => errors += 1,
            }
        }
    }
    let output = JsonOutput {
        files: results
            .iter()
            .map(|r| JsonFileResult {
                path: r.path.clone(),
                html: r.html.clone(),
                diagnostics: r.diagnostics.clone(),
                components: r.components.clone(),
            })
            .collect(),
        summary: JsonSummary {
            files: results.len(),
            errors,
            warnings,
        },
    };
    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}

/// Print diagnostics to stderr with colored severity labels.
fn print_diagnostics(diagnostics: &[Diagnostic], path: &str) {
    let mut shown: Vec<&str> = Vec::new();
    for d in diagnostics {
        let label = match d.severity {
            Severity::Warning => "warn".yellow().bold(),
            Severity::Error => "error".red().bold(),
        };
        let place = match (d.line, d.column) {
            (Some(line), Some(column)) => format!("{}:{}:{}", path, line, column),
            _ => path.to_string(),
        };
        eprintln!("  {} {} [{}] {}", label, place, d.rule, d.message);
        // Say how to fix it, once for each fix in a file
        if let Some(fix) = d.fix.as_deref() {
            if !shown.contains(&fix) {
                shown.push(fix);
                eprintln!("       {} {}", "fix:".dimmed(), fix.dimmed());
            }
        }
    }
}

/// True when a set of findings fails the command: any error, or any finding
/// at all in strict mode.
fn fails(diagnostics: &[Diagnostic], strict: bool) -> bool {
    diagnostics
        .iter()
        .any(|d| strict || d.severity == Severity::Error)
}

/// `inky components`: list the components, or show one.
fn cmd_components(tag: Option<String>, json: bool) {
    let all = catalog::components(&Config::default());
    let components: Vec<&catalog::ComponentInfo> = match &tag {
        Some(name) => {
            let name = name.trim_matches(|c| c == '<' || c == '>');
            match all
                .iter()
                .find(|c| c.tag == name || c.aliases.iter().any(|a| a == name))
            {
                Some(component) => vec![component],
                None => {
                    eprintln!(
                        "{} Unknown component '{}'. Run `inky components` for the list",
                        "error:".red().bold(),
                        name
                    );
                    process::exit(1);
                }
            }
        }
        None => all.iter().collect(),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&components).unwrap());
        return;
    }
    let detailed = tag.is_some();
    for component in components {
        let mut notes = Vec::new();
        if component.since == "v2" {
            notes.push("new in v2".to_string());
        }
        if component.html_element {
            notes.push("also an HTML tag: wrap a plain one in <raw>".to_string());
        }
        for alias in &component.aliases {
            notes.push(format!("also <{alias}>"));
        }
        let notes = if notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", notes.join("; "))
        };
        println!(
            "{}{}",
            format!("<{}>", component.tag).bold(),
            notes.dimmed()
        );
        println!("  {}", component.summary);
        if !detailed {
            continue;
        }
        for attribute in &component.attributes {
            let default = match attribute.default {
                Some(default) => format!(" [default: {default}]"),
                None => String::new(),
            };
            println!(
                "  {}{}  {}",
                attribute.name.cyan(),
                default.dimmed(),
                attribute.description
            );
        }
        println!();
        for line in component.example.lines() {
            println!("    {line}");
        }
    }
    if !detailed {
        println!("\nRun `inky components <tag>` for the attributes and an example.");
    }
}

/// `inky rules`: list the validation rules, or show one.
fn cmd_rules(rule: Option<String>, json: bool) {
    let rules: Vec<&validate::RuleInfo> = match &rule {
        Some(id) => match validate::rule(id) {
            Some(info) => vec![info],
            None => {
                eprintln!(
                    "{} Unknown validation rule '{}'. Run `inky rules` for the list",
                    "error:".red().bold(),
                    id
                );
                process::exit(1);
            }
        },
        None => validate::rules().iter().collect(),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&rules).unwrap());
        return;
    }
    for info in rules {
        let severity = match info.severity {
            Severity::Warning => "warning".yellow(),
            Severity::Error => "error".red(),
        };
        println!("{} ({})", info.id.bold(), severity);
        println!("  {}", info.summary);
        if !info.fix.is_empty() {
            println!("  Fix: {}", info.fix);
        }
        if info.whole_email {
            println!("  Skipped with --fragment.");
        }
    }
}

fn build_directory(
    input_dir: &Path,
    output_dir: Option<&Path>,
    build_ctx: &build::BuildContext,
    builder: &Builder,
    data_source: &DataSource,
) -> bool {
    let json = build_ctx.json;
    let plain_text = build_ctx.plain_text;
    let files = builder::find_template_files(input_dir, output_dir);
    let mut has_warnings = false;
    let mut json_results: Vec<JsonFileResult> = Vec::new();

    if files.is_empty() {
        eprintln!(
            "{} No .inky or .html files found in {}",
            "warning:".yellow().bold(),
            input_dir.display()
        );
        return false;
    }

    for file in &files {
        let built = match builder.build_file(file, input_dir, data_source) {
            Ok(built) => built,
            Err(e) => {
                print_warnings(&e.warnings);
                eprintln!("{} {}: {}", "error:".red().bold(), file.display(), e);
                process::exit(1);
            }
        };
        print_warnings(&built.warnings);

        if json {
            if !built.diagnostics.is_empty() {
                has_warnings = true;
            }
            json_results.push(JsonFileResult {
                path: file.display().to_string(),
                html: Some(built.html),
                diagnostics: built.diagnostics,
                components: Some(built.components),
            });
        } else {
            let out_path = match output_dir {
                Some(dir) => {
                    let dest = to_output_path(file, input_dir, dir);
                    if let Some(parent) = dest.parent() {
                        fs::create_dir_all(parent).unwrap_or_else(|e| {
                            eprintln!(
                                "{} Failed to create directory {}: {}",
                                "error:".red().bold(),
                                parent.display(),
                                e
                            );
                            process::exit(1);
                        });
                    }
                    Some(dest)
                }
                None => None,
            };

            match out_path {
                Some(dest) => {
                    fs::write(&dest, &built.html).unwrap_or_else(|e| {
                        eprintln!(
                            "{} Failed to write {}: {}",
                            "error:".red().bold(),
                            dest.display(),
                            e
                        );
                        process::exit(1);
                    });
                    // A finding's line and column are in the template.
                    print_diagnostics(&built.diagnostics, &file.display().to_string());
                    if !built.diagnostics.is_empty() {
                        has_warnings = true;
                    }
                    eprintln!(
                        "  {} {} → {}",
                        "built".green().bold(),
                        file.display(),
                        dest.display()
                    );
                    if plain_text {
                        if let Some(ref txt) = built.plain_text {
                            let txt_path = dest.with_extension("txt");
                            fs::write(&txt_path, txt).unwrap_or_else(|e| {
                                eprintln!(
                                    "{} Failed to write {}: {}",
                                    "error:".red().bold(),
                                    txt_path.display(),
                                    e
                                );
                            });
                        }
                    }
                }
                None => {
                    print_diagnostics(&built.diagnostics, &file.display().to_string());
                    if !built.diagnostics.is_empty() {
                        has_warnings = true;
                    }
                    println!("<!-- {} -->\n{}\n", file.display(), built.html);
                }
            }
        }
    }

    if json {
        print_json_output(&json_results);
    } else {
        eprintln!(
            "\n{} Transformed {} file(s)",
            "done".green().bold(),
            files.len()
        );
    }

    has_warnings
}

fn cmd_validate(
    input: Option<PathBuf>,
    json: bool,
    strict: bool,
    disable: Vec<String>,
    fragment: bool,
) {
    let cfg = resolve_config(input.clone(), None, None);
    let validate = cfg.validate_options(disable, fragment);
    let (framework_css, variables) = cfg.css(false, false, Vec::new());
    let data_source = resolve_data_source(cfg.data.as_deref());
    let output_mode = if cfg.hybrid {
        OutputMode::Hybrid
    } else {
        OutputMode::Table
    };
    let config = Config {
        column_count: cfg.columns,
        output_mode,
        bulletproof_buttons: cfg.bulletproof_buttons,
        ..Config::default()
    };
    let validate_ctx = build::BuildContext {
        inline_css: true,
        framework_css,
        variables,
        components_dir: cfg.components.clone(),
        output_mode,
        columns: cfg.columns,
        bulletproof_buttons: cfg.bulletproof_buttons,
        plain_text: false,
        json,
        validate: validate.clone(),
    };
    let builder = Builder::new(config, validate_ctx.pipeline_options(), false)
        .with_validate_options(validate);

    match input {
        Some(input) => {
            let input_path = cfg.input.unwrap_or(input);

            let files = if input_path.is_dir() {
                builder::find_template_files(&input_path, None)
            } else {
                vec![input_path.clone()]
            };

            if files.is_empty() {
                eprintln!(
                    "{} No .inky or .html files found in {}",
                    "warning:".yellow().bold(),
                    input_path.display()
                );
                return;
            }

            let input_dir = if input_path.is_dir() {
                &input_path
            } else {
                input_path.parent().unwrap_or(Path::new("."))
            };

            let mut has_errors = false;
            let mut json_results: Vec<JsonFileResult> = Vec::new();

            for file in &files {
                match builder.build_file(file, input_dir, &data_source) {
                    Ok(built) => {
                        print_warnings(&built.warnings);
                        if fails(&built.diagnostics, strict) {
                            has_errors = true;
                        }
                        if json {
                            json_results.push(JsonFileResult {
                                path: file.display().to_string(),
                                html: None,
                                diagnostics: built.diagnostics,
                                components: Some(built.components),
                            });
                        } else if !built.diagnostics.is_empty() {
                            print_diagnostics(&built.diagnostics, &file.display().to_string());
                        } else {
                            eprintln!("  {} {}", "ok".green().bold(), file.display());
                        }
                    }
                    Err(e) => {
                        has_errors = true;
                        print_warnings(&e.warnings);
                        eprintln!("{} {}: {}", "error:".red().bold(), file.display(), e);
                    }
                }
            }

            if json {
                print_json_output(&json_results);
            } else {
                eprintln!("\n  Validated {} file(s)", files.len());
            }

            if has_errors {
                process::exit(1);
            }
        }
        None => {
            let html = read_stdin();
            let cwd = std::env::current_dir().ok();
            let has_errors;
            let mut json_results: Vec<JsonFileResult> = Vec::new();

            match builder.build_source(&html, cwd.as_deref(), None) {
                Ok(built) => {
                    print_warnings(&built.warnings);
                    has_errors = fails(&built.diagnostics, strict);
                    if json {
                        json_results.push(JsonFileResult {
                            path: "stdin".to_string(),
                            html: None,
                            diagnostics: built.diagnostics,
                            components: Some(built.components),
                        });
                    } else {
                        print_diagnostics(&built.diagnostics, "stdin");
                        if built.diagnostics.is_empty() {
                            eprintln!("  {} stdin", "ok".green().bold());
                        }
                    }
                }
                Err(e) => {
                    has_errors = true;
                    print_warnings(&e.warnings);
                    eprintln!("{} stdin: {}", "error:".red().bold(), e);
                }
            }

            if json {
                print_json_output(&json_results);
            } else {
                eprintln!("\n  Validated 1 file(s)");
            }

            if has_errors {
                process::exit(1);
            }
        }
    }
}

fn to_output_path(input: &Path, input_dir: &Path, output_dir: &Path) -> PathBuf {
    util::to_output_path(input, input_dir, output_dir)
}

/// Read all input from stdin, exiting on failure.
fn read_stdin() -> String {
    let mut html = String::new();
    io::stdin().read_to_string(&mut html).unwrap_or_else(|e| {
        eprintln!("{} Failed to read stdin: {}", "error:".red().bold(), e);
        process::exit(1);
    });
    html
}

fn cmd_spam_check(input: Option<PathBuf>, json: bool) {
    let config = Config::default();
    let builder = Builder::new(
        config,
        inky_core::pipeline::PipelineOptions::default(),
        false,
    );

    match input {
        Some(input) => {
            let mut has_issues = false;
            let mut json_results: Vec<JsonFileResult> = Vec::new();

            let files = if input.is_dir() {
                builder::find_template_files(&input, None)
            } else {
                vec![input]
            };

            if files.is_empty() {
                eprintln!("{} No template files found", "warning:".yellow().bold());
                return;
            }

            for file in &files {
                let built = match builder.build_file(
                    file,
                    file.parent().unwrap_or(Path::new(".")),
                    &DataSource::None,
                ) {
                    Ok(built) => built,
                    Err(e) => {
                        print_warnings(&e.warnings);
                        eprintln!("{} {}: {}", "error:".red().bold(), file.display(), e);
                        process::exit(1);
                    }
                };
                print_warnings(&built.warnings);
                let diagnostics = validate::validate_spam(&built.html);

                if json {
                    if !diagnostics.is_empty() {
                        has_issues = true;
                    }
                    json_results.push(JsonFileResult {
                        path: file.display().to_string(),
                        html: None,
                        diagnostics,
                        components: None,
                    });
                } else if diagnostics.is_empty() {
                    eprintln!("  {} {}", "ok".green().bold(), file.display());
                } else {
                    has_issues = true;
                    print_diagnostics(&diagnostics, &file.display().to_string());
                }
            }

            if json {
                print_json_output(&json_results);
            }

            if has_issues {
                process::exit(1);
            }
        }
        None => {
            let html = read_stdin();
            let cwd = std::env::current_dir().ok();
            let built = match builder.build_source(&html, cwd.as_deref(), None) {
                Ok(built) => built,
                Err(e) => {
                    print_warnings(&e.warnings);
                    eprintln!("{} stdin: {}", "error:".red().bold(), e);
                    process::exit(1);
                }
            };
            print_warnings(&built.warnings);
            let diagnostics = validate::validate_spam(&built.html);
            let has_issues = !diagnostics.is_empty();

            if json {
                let results = vec![JsonFileResult {
                    path: "stdin".to_string(),
                    html: None,
                    diagnostics,
                    components: None,
                }];
                print_json_output(&results);
            } else {
                if diagnostics.is_empty() {
                    eprintln!("  {} stdin", "ok".green().bold());
                } else {
                    print_diagnostics(&diagnostics, "stdin");
                }
            }

            if has_issues {
                process::exit(1);
            }
        }
    }
}

fn write_output(content: &str, path: Option<&std::path::Path>) {
    match path {
        Some(p) => {
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).unwrap_or_else(|e| {
                    eprintln!(
                        "{} Failed to create directory {}: {}",
                        "error:".red().bold(),
                        parent.display(),
                        e
                    );
                    process::exit(1);
                });
            }
            fs::write(p, content).unwrap_or_else(|e| {
                eprintln!(
                    "{} Failed to write {}: {}",
                    "error:".red().bold(),
                    p.display(),
                    e
                );
                process::exit(1);
            });
        }
        None => print!("{}", content),
    }
}
