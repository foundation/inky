mod accordion;
mod alert;
mod badge;
mod block_grid;
mod blockquote;
mod button;
mod callout;
mod card;
mod code_box;
mod column;
mod container;
mod data_table;
mod divider;
mod helpers;
mod hero;
mod inky;
mod menu;
mod outlook;
mod page;
pub(crate) mod preview;
pub(crate) mod registry;
mod row;
mod social;
mod spacer;
mod video;
mod wrapper;

use scraper::ElementRef;

use crate::config::Config;

pub use registry::AttributeInfo;
pub(crate) use registry::{
    names_of, parsed_tags, ComponentDef, Registry, Role, ValueKind, COMPONENTS, OLDER_SIZES,
    THEME_COLORS,
};

/// A component element paired with its already-rendered inner HTML.
///
/// In the single-pass renderer, children are transformed before their
/// parent component runs, so `inner` holds finished output — components
/// must use it instead of `element.inner_html()`.
pub struct El<'a> {
    pub element: ElementRef<'a>,
    pub inner: String,
    /// Classes injected by the renderer (e.g. `float-center` inside `<center>`).
    pub extra_classes: Vec<String>,
    /// The component the element is: it says which attributes it reads.
    def: &'static ComponentDef,
}

impl<'a> El<'a> {
    pub(crate) fn new(element: ElementRef<'a>, inner: String, def: &'static ComponentDef) -> Self {
        Self {
            element,
            inner,
            extra_classes: Vec::new(),
            def,
        }
    }

    /// The attribute's value, encoded for HTML (see [`crate::attrs::get_attr`]).
    pub fn attr(&self, name: &str) -> Option<String> {
        crate::attrs::get_attr(&self.element, name)
    }

    /// The attribute's value for use inside a `style` attribute: one CSS
    /// value, so it cannot add a declaration.
    pub fn css_attr(&self, name: &str) -> Option<String> {
        // Cut first, then encode: cutting an encoded value at `;` would cut
        // through an entity.
        self.element
            .value()
            .attr(name)
            .map(|value| crate::attrs::escape_html(&crate::attrs::css_value(value)))
    }

    pub fn has_attr(&self, name: &str) -> bool {
        self.element.value().attr(name).is_some()
    }

    pub fn classes(&self) -> Vec<String> {
        let mut classes = crate::attrs::get_classes(&self.element);
        classes.extend(self.extra_classes.iter().cloned());
        classes
    }

    pub fn has_class(&self, class: &str) -> bool {
        self.classes().iter().any(|c| c == class)
    }

    /// The attributes the component does not read itself, as ` key="value"`
    /// pairs: they are copied to the output.
    pub fn attrs(&self) -> String {
        crate::attrs::get_attrs(&self.element, |name| self.def.reads(name))
    }

    pub fn inner(&self) -> &str {
        &self.inner
    }
}

/// Context threaded through the render walk to component functions.
pub struct RenderCtx<'a> {
    pub config: &'a Config,
    /// The components of this configuration, by tag name.
    pub(crate) registry: &'a Registry,
    /// True anywhere inside a `<center>` component (menu items add float-center).
    pub inside_center: bool,
}

/// Makes the output of a component from its element.
pub(crate) type ComponentFn = fn(&El, &RenderCtx) -> String;
