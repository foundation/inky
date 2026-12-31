/// Output mode for generated HTML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputMode {
    /// Pure table-based layout (maximum email client compatibility).
    #[default]
    Table,
    /// Hybrid: `<div>` layout for modern clients with MSO ghost table fallbacks for Outlook.
    Hybrid,
}

/// Configuration for the Inky parser.
#[derive(Debug, Clone)]
pub struct Config {
    pub column_count: u32,
    pub components: ComponentNames,
    pub output_mode: OutputMode,
    /// Generate VML bulletproof buttons for Outlook compatibility.
    pub bulletproof_buttons: bool,
}

/// Customizable tag names for each Inky component.
#[derive(Debug, Clone)]
pub struct ComponentNames {
    pub button: String,
    pub row: String,
    pub columns: String,
    pub container: String,
    pub callout: String,
    pub inky: String,
    /// The table around the whole email: `<page>`.
    pub page: String,
    pub block_grid: String,
    pub menu: String,
    pub menu_item: String,
    pub center: String,
    pub spacer: String,
    pub wrapper: String,
    pub h_line: String,
    pub divider: String,
    pub image: String,
    pub outlook: String,
    pub not_outlook: String,
    pub video: String,
    /// The preview line of the inbox. `<preheader>` is the name in the
    /// documentation; `preview` is the other name Inky accepts for it.
    pub preheader: String,
    pub preview: String,
    pub hero: String,
    pub social: String,
    pub social_link: String,
    pub accordion: String,
    pub accordion_item: String,
    pub card: String,
    pub alert: String,
    pub badge: String,
    pub code_box: String,
    pub data_table: String,
    pub blockquote: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            column_count: 12,
            components: ComponentNames::default(),
            output_mode: OutputMode::default(),
            bulletproof_buttons: false,
        }
    }
}

impl ComponentNames {
    /// v1 (legacy) tag names: the column tag is `<columns>`.
    pub fn v1() -> Self {
        Self {
            columns: "columns".into(),
            ..Self::default()
        }
    }

    /// Returns all component tag names that the parser should match, each
    /// one once. Includes both v1 and v2 names so the parser handles both.
    ///
    /// `<image>` is not in it: it is pre-processed before parsing, because
    /// html5ever converts `<image>` to `<img>`.
    pub fn all_tags(&self) -> Vec<&str> {
        crate::components::parsed_tags(self)
    }
}

impl Default for ComponentNames {
    /// The v2 tag names. The v1 names `<columns>` and `<h-line>` are
    /// recognized too: they are other names of `<column>` and `<divider>`.
    fn default() -> Self {
        Self {
            button: "button".into(),
            row: "row".into(),
            columns: "column".into(),
            container: "container".into(),
            callout: "callout".into(),
            inky: "inky".into(),
            page: "page".into(),
            block_grid: "block-grid".into(),
            menu: "menu".into(),
            menu_item: "item".into(),
            center: "center".into(),
            spacer: "spacer".into(),
            wrapper: "wrapper".into(),
            h_line: "h-line".into(),
            divider: "divider".into(),
            image: "image".into(),
            outlook: "outlook".into(),
            not_outlook: "not-outlook".into(),
            video: "video".into(),
            preheader: "preheader".into(),
            preview: "preview".into(),
            hero: "hero".into(),
            social: "social".into(),
            social_link: "social-link".into(),
            accordion: "accordion".into(),
            accordion_item: "accordion-item".into(),
            card: "card".into(),
            alert: "alert".into(),
            badge: "badge".into(),
            code_box: "code-box".into(),
            data_table: "data-table".into(),
            blockquote: "blockquote".into(),
        }
    }
}
