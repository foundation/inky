//! `unknown-attribute`: an attribute on a component that the component does
//! not read.
//!
//! A component copies an attribute it does not read to its output. That is
//! right for `id`, `style` or `data-*`, and wrong for a misspelled `color`
//! or an `offset` that was never an attribute: the email builds, and the
//! attribute does nothing.

use super::context::SourceContext;
use super::source::nearest_name;
use super::Diagnostic;
use crate::components::{ComponentDef, Registry, Role};
use crate::migrate::BUTTON_CORNER_CLASSES;

/// What to write in place of `<button radius>` or `<button rounded>`. Both
/// were flags of one button, with the names of the v1 classes.
const BUTTON_CORNERS_FIX: &str = "Take the attribute off and set $button-radius in the theme: \
    every button takes it (4px for round corners, 500px for a pill). \
    A bulletproof button also takes radius=\"8\", in pixels, for Outlook for Windows.";

/// HTML attributes that mean something on the elements a component writes
/// (a table, a cell, a link, an image, a video), so that copying them to
/// the output is what the author wants.
const HTML_ATTRIBUTES: &[&str] = &[
    // Global
    "accesskey",
    "class",
    "dir",
    "hidden",
    "id",
    "itemid",
    "itemprop",
    "itemref",
    "itemscope",
    "itemtype",
    "lang",
    "name",
    "role",
    "style",
    "tabindex",
    "title",
    "translate",
    // Tables and cells
    "align",
    "background",
    "bgcolor",
    "border",
    "cellpadding",
    "cellspacing",
    "colspan",
    "headers",
    "height",
    "nowrap",
    "rowspan",
    "scope",
    "summary",
    "valign",
    "width",
    // Links
    "download",
    "href",
    "hreflang",
    "rel",
    "target",
    "type",
    // Images
    "alt",
    "decoding",
    "ismap",
    "loading",
    "sizes",
    "src",
    "srcset",
    "usemap",
    // Video
    "autoplay",
    "controls",
    "loop",
    "muted",
    "playsinline",
    "poster",
    "preload",
    // Form controls
    "checked",
    "disabled",
    "for",
    "value",
];

/// Prefixes of attributes that carry data or belong to a script framework.
const OPEN_PREFIXES: &[&str] = &["data-", "aria-", "x-", "v-", "hx-", "ng-", "on"];

pub(crate) fn check_unknown_attribute(ctx: &SourceContext) -> Vec<Diagnostic> {
    let index = ctx.template.index();
    let registry = Registry::new(&ctx.config.components);
    let mut diags = Vec::new();
    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        let Some(found) = registry.get(&tag.name) else {
            continue;
        };
        // Template code between the attributes (`{% if wide %}expand{% endif %}`)
        // is scanned as attributes, and its words are not attribute names.
        if !tag.attrs.iter().all(|(name, _)| is_attribute_name(name)) {
            continue;
        }
        let is_button = tag.name == ctx.config.components.button;
        for (name, value) in &tag.attrs {
            // `radius="8"` is read, a bare `radius` is not.
            let corner_flag = is_button
                && BUTTON_CORNER_CLASSES.contains(&name.as_str())
                && value.as_deref().is_none_or(str::is_empty);
            let (message, fix) = if corner_flag {
                (
                    format!(
                        "<{} {name}> does nothing — every button takes its corners from the variable $button-radius",
                        tag.name
                    ),
                    BUTTON_CORNERS_FIX.to_string(),
                )
            } else if found.def.reads(name) || is_html_attribute(name) {
                continue;
            } else {
                (
                    format!(
                        "<{}> has no attribute \"{name}\" — it is copied to the output and does nothing",
                        tag.name
                    ),
                    fix(found.def, &tag.name, name, value.as_deref()),
                )
            };
            diags.push(
                Diagnostic::warning("unknown-attribute", message)
                    .with_fix(fix)
                    .at_tag(index, tag),
            );
        }
    }
    diags
}

/// True for a name made of the characters an attribute name has in a
/// template. `{%`, `}}` and `*|IF|*` are not.
fn is_attribute_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.' | '@'))
}

fn is_html_attribute(name: &str) -> bool {
    HTML_ATTRIBUTES.contains(&name)
        || OPEN_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        // `:class`, `@click`, `xml:lang`, `x-on:click.prevent`
        || name.contains([':', '@', '.'])
}

/// What to write in place of the attribute.
fn fix(def: &ComponentDef, tag: &str, name: &str, value: Option<&str>) -> String {
    if def.role == Role::Column && name == "offset" {
        let n = value
            .map(str::trim)
            .filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()))
            .unwrap_or("N");
        return format!("An offset is a class: class=\"large-offset-{n}\".");
    }
    let reads: Vec<&str> = def
        .attributes
        .iter()
        .map(|attribute| attribute.name)
        .collect();
    if let Some(near) = nearest_name(name, &reads) {
        return format!("Did you mean \"{near}\"?");
    }
    if reads.is_empty() {
        format!("<{tag}> reads no attributes of its own.")
    } else {
        format!("<{tag}> reads: {}.", reads.join(", "))
    }
}
