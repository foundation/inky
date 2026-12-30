//! `inky serve`: build a directory into memory, serve it for preview, and
//! build again when something changes.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use colored::Colorize;
use inky_core::build::Builder;

use crate::failure::Outcome;
use crate::project::Project;
use crate::report;
use crate::templates::{self, DataSource};
use crate::watcher::{self, Watcher};

/// A rendered template held in memory.
struct RenderedTemplate {
    html: String,
}

type Templates = Arc<RwLock<HashMap<String, RenderedTemplate>>>;

/// Global version counter incremented on each rebuild.
static VERSION: AtomicU64 = AtomicU64::new(1);

fn header(line: &str) -> tiny_http::Header {
    line.parse().unwrap()
}

pub fn cmd_serve(project: Project, host: String, port: u16) -> Outcome {
    let mut data = project.data_source()?;
    let input = project.input.clone().ok_or(
        "No input directory specified. Use `inky serve <dir>` or set \"src\" in inky.config.json",
    )?;
    if !input.is_dir() {
        return Err(format!("Input path '{}' is not a directory", input.display()).into());
    }
    let input = std::fs::canonicalize(&input).unwrap_or(input);

    let builder = project.builder_without_files();

    // Build all templates into memory
    let templates: Templates = Arc::new(RwLock::new(HashMap::new()));
    build_all_templates(&input, &builder, &data, &templates);

    let addr = format!("{}:{}", host, port);
    let server = tiny_http::Server::http(&addr)
        .map_err(|e| format!("Failed to start server on {}: {}", addr, e))?;

    let display_host = if host == "0.0.0.0" {
        "localhost"
    } else {
        host.as_str()
    };
    eprintln!(
        "\n  {} http://{}:{}",
        "serving".green().bold(),
        display_host,
        port
    );
    if host == "0.0.0.0" {
        eprintln!(
            "  {} listening on all interfaces — templates are visible to your network",
            "note:".yellow().bold()
        );
    }
    eprintln!("  {} {}", "watching".cyan().bold(), input.display());
    eprintln!("  press {} to stop\n", "Ctrl+C".bold());

    // Rebuild on another thread when something changes
    let watcher = Watcher::start(&input, project.data.as_deref(), None)?;
    let watched = Arc::clone(&templates);
    let watched_input = input.clone();
    let data_path = project.data.clone();
    std::thread::spawn(move || {
        let reason = watcher.run(|changes| {
            let mut rebuild = changes.rescan || !changes.files.is_empty();
            if changes.data {
                eprintln!("  data file changed, reloading...");
                rebuild |= watcher::reload_data(&mut data, data_path.as_deref());
            }
            if rebuild {
                eprintln!("  rebuilding templates...");
                build_all_templates(&watched_input, &builder, &data, &watched);
                VERSION.fetch_add(1, Ordering::Relaxed);
                eprintln!("  {} templates updated", "done".green().bold());
            }
        });
        // The server goes on with the templates it has.
        eprintln!("{} {}", "error:".red().bold(), reason);
    });

    // Handle HTTP requests
    for request in server.incoming_requests() {
        let url = request.url().to_string();

        let response = if url == "/_poll" {
            let version = VERSION.load(Ordering::Relaxed);
            tiny_http::Response::from_string(version.to_string())
                .with_header(header("Content-Type: text/plain"))
                .with_header(header("Cache-Control: no-cache"))
        } else if url == "/" {
            tiny_http::Response::from_string(build_index_page(&templates, port))
                .with_header(header("Content-Type: text/html; charset=utf-8"))
        } else {
            // Strip leading slash to get the template name
            let name = url.trim_start_matches('/');
            let state = templates.read().unwrap();
            match state.get(name) {
                Some(template) => {
                    tiny_http::Response::from_string(inject_reload_script(&template.html))
                        .with_header(header("Content-Type: text/html; charset=utf-8"))
                }
                None => tiny_http::Response::from_string("404 Not Found")
                    .with_status_code(404)
                    .with_header(header("Content-Type: text/plain")),
            }
        };
        let _ = request.respond(response);
    }
    Ok(())
}

fn build_all_templates(input: &Path, builder: &Builder, data: &DataSource, templates: &Templates) {
    let files = templates::find(input, None);

    // Templates that no longer exist on disk stop being served; templates
    // that fail to build this round keep serving their last good version.
    let current: HashSet<String> = files.iter().map(|f| template_name(f, input)).collect();

    let mut state = templates.write().unwrap();
    state.retain(|name, _| current.contains(name));

    for file in &files {
        let name = template_name(file, input);
        match templates::build_file(builder, file, input, data) {
            Ok(built) => {
                report::print_warnings(&built.warnings);
                report::print_diagnostics_brief(&built.diagnostics, &name);
                eprintln!("  {} {}", "built".green().bold(), name);
                state.insert(name, RenderedTemplate { html: built.html });
            }
            Err(e) => {
                report::print_warnings(&e.warnings);
                eprintln!("  {} {}: {}", "error:".red().bold(), name, e);
                // keep the previous rendered version, if any
            }
        }
    }
}

/// Derive a template name from a file path relative to the input directory.
/// e.g. /path/to/input/welcome.inky -> "welcome.html"
fn template_name(file: &Path, input_dir: &Path) -> String {
    let relative = file.strip_prefix(input_dir).unwrap_or(file);
    let mut name = relative.to_string_lossy().to_string();
    if name.ends_with(".inky") {
        name = name[..name.len() - 5].to_string() + ".html";
    }
    name
}

fn build_index_page(templates: &Templates, port: u16) -> String {
    let state = templates.read().unwrap();
    let mut names: Vec<&String> = state.keys().collect();
    names.sort();

    let mut links = String::new();
    for name in &names {
        links.push_str(&format!(
            "        <li><a href=\"/{}\">{}</a></li>\n",
            name, name
        ));
    }

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Inky Dev Server</title>
    <style>
        body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; max-width: 600px; margin: 40px auto; padding: 0 20px; color: #333; }}
        h1 {{ font-size: 1.5em; }}
        ul {{ list-style: none; padding: 0; }}
        li {{ padding: 8px 0; border-bottom: 1px solid #eee; }}
        a {{ color: #0066cc; text-decoration: none; }}
        a:hover {{ text-decoration: underline; }}
        .info {{ color: #888; font-size: 0.9em; margin-top: 20px; }}
    </style>
</head>
<body>
    <h1>Inky Dev Server</h1>
    <p>{} template(s) found:</p>
    <ul>
{}    </ul>
    <p class="info">Serving on port {}. Templates auto-reload on file changes.</p>
</body>
</html>"#,
        names.len(),
        links,
        port
    )
}

fn inject_reload_script(html: &str) -> String {
    let script = r#"<script>
(function(){
  var v = 0;
  setInterval(function(){
    fetch('/_poll').then(function(r){return r.text()}).then(function(t){
      var nv = parseInt(t);
      if(v && nv !== v) location.reload();
      v = nv;
    }).catch(function(){});
  }, 500);
})();
</script>"#;

    let body_re = regex::Regex::new(r"(?i)</body>").unwrap();
    if let Some(pos) = body_re.find_iter(html).last().map(|m| m.start()) {
        let mut result = String::with_capacity(html.len() + script.len() + 1);
        result.push_str(&html[..pos]);
        result.push_str(script);
        result.push('\n');
        result.push_str(&html[pos..]);
        result
    } else {
        // No </body> tag, append at the end
        format!("{}\n{}", html, script)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inject_reload_script_multibyte_body_offset() {
        let html = "<html><body>İİİ content</body></html>";
        let out = inject_reload_script(html);
        let script_pos = out.find("<script>").unwrap();
        let body_close = out.find("</body>").unwrap();
        assert!(script_pos < body_close);
        assert!(out.contains("İİİ content"));
    }
}
