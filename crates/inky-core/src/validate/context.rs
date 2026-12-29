//! What the checks look at.
//!
//! A template is read once: every check gets the same parsed document and
//! the same index of source tags. Before, each check parsed the template
//! for itself.

use std::cell::OnceCell;

use scraper::Html;

use super::locate::SourceIndex;
use crate::config::Config;

/// One template text, prepared for the checks.
pub(crate) struct Template<'a> {
    html: &'a str,
    index: SourceIndex<'a>,
    /// The template with a placeholder in place of each `<raw>` block.
    without_raw: String,
    doc: OnceCell<Html>,
    doc_without_raw: OnceCell<Html>,
}

impl<'a> Template<'a> {
    pub fn new(html: &'a str) -> Self {
        let (_, without_raw) = crate::extract_raws(html);
        Self {
            html,
            index: SourceIndex::new(html),
            without_raw,
            doc: OnceCell::new(),
            doc_without_raw: OnceCell::new(),
        }
    }

    /// The template as written.
    pub fn html(&self) -> &'a str {
        self.html
    }

    /// The opening tags of the template, with their positions.
    pub fn index(&self) -> &SourceIndex<'a> {
        &self.index
    }

    /// The parsed template, raw blocks included: raw content reaches the
    /// email as written, so the checks on plain HTML look at it.
    pub fn doc(&self) -> &Html {
        self.doc.get_or_init(|| Html::parse_fragment(self.html))
    }

    /// The parsed template without its raw blocks. A tag inside `<raw>` is
    /// not transformed, so it is not an Inky component: the component checks
    /// look here.
    pub fn doc_without_raw(&self) -> &Html {
        if self.without_raw == self.html {
            return self.doc();
        }
        self.doc_without_raw
            .get_or_init(|| Html::parse_fragment(&self.without_raw))
    }
}

/// What a check of the template looks at.
pub(crate) struct SourceContext<'a> {
    pub config: &'a Config,
    /// The template as written. A finding about one element is reported
    /// here, so it has a line and a column.
    pub template: Template<'a>,
    /// The template with its layout, includes and custom components in
    /// place, when it has any.
    assembled: Option<Template<'a>>,
}

impl<'a> SourceContext<'a> {
    pub fn new(html: &'a str, assembled: Option<&'a str>, config: &'a Config) -> Self {
        Self {
            config,
            template: Template::new(html),
            assembled: assembled.map(Template::new),
        }
    }

    /// What the rules about a whole email look at: the layout may be what
    /// holds the container or the preheader.
    pub fn whole(&self) -> &Template<'a> {
        self.assembled.as_ref().unwrap_or(&self.template)
    }
}

/// What a check of the built email looks at.
pub(crate) struct OutputContext<'a> {
    html: &'a str,
    doc: OnceCell<Html>,
    text: OnceCell<String>,
}

impl<'a> OutputContext<'a> {
    pub fn new(html: &'a str) -> Self {
        Self {
            html,
            doc: OnceCell::new(),
            text: OnceCell::new(),
        }
    }

    pub fn html(&self) -> &'a str {
        self.html
    }

    pub fn doc(&self) -> &Html {
        self.doc.get_or_init(|| Html::parse_fragment(self.html))
    }

    /// The text a reader sees: no styles, scripts or head.
    pub fn text(&self) -> &str {
        self.text.get_or_init(|| {
            let mut text = String::new();
            visible_text(&self.doc().root_element(), &mut text);
            text
        })
    }
}

fn visible_text(element: &scraper::ElementRef, text: &mut String) {
    for child in element.children() {
        if let Some(child) = scraper::ElementRef::wrap(child) {
            if matches!(child.value().name(), "style" | "script" | "head") {
                continue;
            }
            visible_text(&child, text);
        } else if let Some(t) = child.value().as_text() {
            text.push_str(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn a_template_is_parsed_once() {
        let template = Template::new("<p>Hi</p><raw><img></raw>");
        assert!(std::ptr::eq(template.doc(), template.doc()));
        assert!(std::ptr::eq(
            template.doc_without_raw(),
            template.doc_without_raw()
        ));
    }

    #[test]
    fn a_template_without_raw_blocks_has_one_document() {
        let template = Template::new("<p>Hi</p>");
        assert!(std::ptr::eq(template.doc(), template.doc_without_raw()));
    }

    #[test]
    fn raw_content_is_only_in_the_whole_document() {
        let template = Template::new("<p>Hi</p><raw><img></raw>");
        let img = scraper::Selector::parse("img").unwrap();
        assert_eq!(template.doc().select(&img).count(), 1);
        assert_eq!(template.doc_without_raw().select(&img).count(), 0);
    }

    #[test]
    fn the_whole_email_is_the_template_unless_a_layout_completes_it() {
        let config = Config::default();
        let alone = SourceContext::new("<p>Hi</p>", None, &config);
        assert_eq!(alone.whole().html(), "<p>Hi</p>");

        let assembled = "<container><p>Hi</p></container>";
        let in_layout = SourceContext::new("<p>Hi</p>", Some(assembled), &config);
        assert_eq!(in_layout.template.html(), "<p>Hi</p>");
        assert_eq!(in_layout.whole().html(), assembled);
    }

    #[test]
    fn the_text_of_an_email_leaves_out_its_styles() {
        let email = OutputContext::new("<style>p { color: red }</style><p>Hello</p>");
        assert_eq!(email.text(), "Hello");
        assert!(std::ptr::eq(email.text(), email.text()));
    }
}
