//! `inky components`, `inky rules` and `inky variables`: what Inky knows,
//! as a list.

use colored::Colorize;
use inky_core::catalog;
use inky_core::reference;
use inky_core::scss::{self, VariableInfo};
use inky_core::validate::{self, Severity};
use inky_core::Config;

use crate::failure::Outcome;

/// What `inky components` writes for a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ComponentFormat {
    /// The catalog: every tag with its attributes and an example
    Json,
    /// Custom data for VS Code and the editors built on it
    HtmlData,
    /// web-types for the JetBrains editors
    WebTypes,
}

/// `inky components`: list the components, or show one.
pub fn cmd_components(tag: Option<String>, format: Option<ComponentFormat>) -> Outcome {
    let all = catalog::components(&Config::default());
    let components: Vec<&catalog::ComponentInfo> = match &tag {
        Some(name) => {
            let name = name.trim_matches(|c| c == '<' || c == '>');
            let component = all
                .iter()
                .find(|c| c.tag == name || c.aliases.iter().any(|a| a == name))
                .ok_or_else(|| {
                    format!("Unknown component '{name}'. Run `inky components` for the list")
                })?;
            vec![component]
        }
        None => all.iter().collect(),
    };

    match format {
        Some(ComponentFormat::Json) => {
            println!("{}", serde_json::to_string_pretty(&components).unwrap());
            return Ok(());
        }
        Some(ComponentFormat::HtmlData) => {
            print!("{}", reference::html_data(&owned(&components)));
            return Ok(());
        }
        Some(ComponentFormat::WebTypes) => {
            print!(
                "{}",
                reference::web_types(&owned(&components), env!("CARGO_PKG_VERSION"))
            );
            return Ok(());
        }
        None => {}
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
                // The descriptions mark code with backticks, for Markdown.
                attribute.description.replace('`', "")
            );
            if !attribute.values.is_empty() {
                println!("    {}", attribute.values.join(" | ").dimmed());
            }
        }
        println!();
        for line in component.example.lines() {
            println!("    {line}");
        }
    }
    if !detailed {
        println!("\nRun `inky components <tag>` for the attributes and an example.");
    }
    Ok(())
}

/// `inky rules`: list the validation rules, or show one.
pub fn cmd_rules(rule: Option<String>, json: bool) -> Outcome {
    let rules: Vec<&validate::RuleInfo> = match &rule {
        Some(id) => {
            let info = validate::rule(id).ok_or_else(|| {
                format!("Unknown validation rule '{id}'. Run `inky rules` for the list")
            })?;
            vec![info]
        }
        None => validate::rules().iter().collect(),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&rules).unwrap());
        return Ok(());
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
    Ok(())
}

/// `inky variables`: list the variables of the stylesheet, or show one.
pub fn cmd_variables(name: Option<String>, json: bool) -> Outcome {
    let variables: Vec<&VariableInfo> = match &name {
        Some(name) => vec![scss::variable(name.trim().trim_start_matches('$'))?],
        None => scss::variables().iter().collect(),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&variables).unwrap());
        return Ok(());
    }
    let mut group = "";
    for variable in variables {
        if variable.group != group {
            group = &variable.group;
            println!("{}", group.bold());
        }
        println!(
            "  {} {}",
            variable.name.cyan(),
            format!("[default: {}]", variable.default).dimmed()
        );
        if let Some(description) = &variable.description {
            println!("    {description}");
        }
    }
    if name.is_none() {
        println!("\nSet one with `--var name=value`, or under `variables` in inky.config.json.");
    }
    Ok(())
}

fn owned(components: &[&catalog::ComponentInfo]) -> Vec<catalog::ComponentInfo> {
    components.iter().map(|c| (*c).clone()).collect()
}
