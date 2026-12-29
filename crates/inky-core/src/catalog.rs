//! The list of Inky components: what each one is for, its attributes and a
//! working example. Tools and agents read it to learn the language without
//! reading the documentation (`inky components --json`, `Inky::components()`
//! in the bindings).

use crate::components::COMPONENTS;
use crate::config::Config;

pub use crate::components::AttributeInfo;

/// One component.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct ComponentInfo {
    /// The tag name, as configured.
    pub tag: String,
    pub summary: &'static str,
    /// `"v1"` when Inky v1 has the component too, `"v2"` when it is new.
    pub since: &'static str,
    /// Other names Inky accepts for the tag: the v1 name of a tag that v2
    /// renamed (`columns`, `h-line`), and `preview` for `preheader`.
    pub aliases: Vec<String>,
    /// The tag is also a standard HTML element. Inky transforms every one;
    /// wrap one in `<raw>` to keep it as plain HTML.
    pub html_element: bool,
    pub attributes: Vec<AttributeInfo>,
    /// A working example, written with the default tag names.
    pub example: &'static str,
}

/// Every component, in the order of the component reference.
pub fn components(config: &Config) -> Vec<ComponentInfo> {
    let names = &config.components;
    COMPONENTS
        .iter()
        .map(|def| {
            let tag = def.tag(names);
            ComponentInfo {
                tag: tag.to_string(),
                summary: def.summary,
                since: def.since,
                aliases: def
                    .alias_names(names)
                    .into_iter()
                    .map(String::from)
                    .collect(),
                html_element: crate::validate::is_html_element(tag),
                attributes: def.attributes.to_vec(),
                example: def.example,
            }
        })
        .collect()
}

/// How often a template uses one component.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct ComponentUse {
    /// The tag name of the component. Another name of the tag (`columns`,
    /// `preview`) counts for its component.
    pub tag: String,
    pub count: usize,
    /// The tag is also a standard HTML element, which Inky took over.
    pub html_element: bool,
}

/// The components a template uses, in the order they first appear. Content
/// inside `<raw>` is not counted: Inky leaves it as written.
pub fn usage(html: &str, config: &Config) -> Vec<ComponentUse> {
    let components = components(config);
    let index = crate::validate::locate::SourceIndex::new(html);
    let mut used: Vec<ComponentUse> = Vec::new();
    for tag in index.tags.iter().filter(|tag| !tag.in_raw) {
        let Some(component) = components
            .iter()
            .find(|c| c.tag != "raw" && (c.tag == tag.name || c.aliases.contains(&tag.name)))
        else {
            continue;
        };
        match used.iter_mut().find(|u| u.tag == component.tag) {
            Some(entry) => entry.count += 1,
            None => used.push(ComponentUse {
                tag: component.tag.clone(),
                count: 1,
                html_element: component.html_element,
            }),
        }
    }
    used
}
