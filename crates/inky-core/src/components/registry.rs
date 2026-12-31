//! The table of components: for each one its names, how it is rendered, the
//! attributes it reads and what the catalog says about it.
//!
//! This is the one place that lists the components. The renderer, the
//! catalog and the validator all read it. To add a component, add its name
//! to [`ComponentNames`] and its entry to [`COMPONENTS`].

use std::collections::HashMap;

use super::{
    accordion, alert, badge, block_grid, blockquote, button, callout, card, code_box, column,
    container, data_table, divider, hero, inky, menu, outlook, page, preview, row, social, spacer,
    video, wrapper, ComponentFn,
};
use crate::config::ComponentNames;

/// What the value of an attribute is, when it is more than text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum ValueKind {
    Text,
    /// A CSS color, written into a style of the output.
    Color,
}

impl ValueKind {
    fn is_text(&self) -> bool {
        *self == Self::Text
    }
}

/// One attribute of a component.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct AttributeInfo {
    pub name: &'static str,
    /// The value used when the attribute is left out, if there is one.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub default: Option<&'static str>,
    /// A sentence or two of plain text. Code in it, such as a class or a
    /// value, is between backticks.
    pub description: &'static str,
    /// `"color"` for an attribute that takes a CSS color.
    #[cfg_attr(
        feature = "serialize",
        serde(skip_serializing_if = "ValueKind::is_text")
    )]
    pub value: ValueKind,
    /// The words the attribute takes, when it takes one of a few. Empty
    /// for an attribute that takes any text.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub values: &'static [&'static str],
    /// Names that some of the values had before and that still work:
    /// `(older name, value)`. The catalog does not list them.
    #[cfg_attr(feature = "serialize", serde(skip))]
    pub older_values: &'static [(&'static str, &'static str)],
    /// The component does not use the attribute itself: it is copied to the
    /// output, where the stylesheet or the mail client reads it.
    #[cfg_attr(feature = "serialize", serde(skip))]
    pub(crate) kept: bool,
    /// The attribute is written without a value: `<button expand>`.
    #[cfg_attr(feature = "serialize", serde(skip))]
    pub(crate) bare: bool,
}

impl AttributeInfo {
    /// The attribute takes a CSS color.
    const fn color(self) -> Self {
        Self {
            value: ValueKind::Color,
            ..self
        }
    }

    /// The attribute takes one of these words.
    const fn values(self, values: &'static [&'static str]) -> Self {
        Self { values, ..self }
    }

    /// Older names of some of the values: `(older name, value)`.
    const fn older_values(self, older_values: &'static [(&'static str, &'static str)]) -> Self {
        Self {
            older_values,
            ..self
        }
    }

    /// The attribute is written without a value.
    const fn bare(self) -> Self {
        Self { bare: true, ..self }
    }

    /// The attribute is copied to the output as it is.
    const fn kept(self) -> Self {
        Self { kept: true, ..self }
    }

    /// True when `value` is one of the words the attribute takes, or an
    /// older name of one.
    pub(crate) fn takes(&self, value: &str) -> bool {
        self.values.contains(&value) || self.older_values.iter().any(|(older, _)| *older == value)
    }
}

/// The colors of the theme, as the `color` of a button, a callout and a
/// code box names them. Each is a variable of the stylesheet
/// (`$primary-color`). They are the words of Yeti, the Foundation framework
/// for sites, in its order.
pub(crate) const THEME_COLORS: &[&str] = &["primary", "secondary", "success", "warning", "alert"];

/// The sizes of a component, smallest first. `md` is the size of a
/// component that names none.
const SIZES: &[&str] = &["xs", "sm", "md", "lg"];

/// The sizes by the names they had before, which are also their classes in
/// the stylesheet: `(older name, value)`.
pub(crate) const OLDER_SIZES: &[(&str, &str)] = &[("tiny", "xs"), ("small", "sm"), ("large", "lg")];

/// The sides text is aligned to.
const SIDES: &[&str] = &["left", "center", "right"];

const fn attr(name: &'static str, description: &'static str) -> AttributeInfo {
    AttributeInfo {
        name,
        default: None,
        description,
        value: ValueKind::Text,
        values: &[],
        older_values: &[],
        kept: false,
        bare: false,
    }
}

const fn attr_default(
    name: &'static str,
    default: &'static str,
    description: &'static str,
) -> AttributeInfo {
    AttributeInfo {
        name,
        default: Some(default),
        description,
        value: ValueKind::Text,
        values: &[],
        older_values: &[],
        kept: false,
        bare: false,
    }
}

const CLASS: AttributeInfo = attr("class", "Extra CSS classes, kept on the output.");

/// A tag name: one the configuration can change, or a fixed one.
#[derive(Clone, Copy)]
pub(crate) enum Name {
    Configured(fn(&ComponentNames) -> &str),
    Fixed(&'static str),
}

impl Name {
    pub(crate) fn get<'a>(&self, names: &'a ComponentNames) -> &'a str {
        match self {
            Name::Configured(field) => field(names),
            Name::Fixed(name) => name,
        }
    }
}

/// Another name a component goes by.
pub(crate) struct Alias {
    pub name: Name,
    /// The render function of this name, when its output is not that of
    /// the component (`<h-line>` keeps its v1 class).
    pub render: Option<ComponentFn>,
}

/// What the engine does with a component besides calling its render
/// function. Most components are [`Role::Plain`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Plain,
    /// Counts its sibling columns to find its size and position.
    Column,
    /// `align="center"` renders it as if it were inside `<center>`.
    Menu,
    /// Stays in the output and centers its children.
    Center,
    /// Its children are rendered as the children of a `<center>`.
    Page,
    /// Its `<td>` cells are protected from the HTML parser.
    BlockGrid,
    /// Its rows are put in a `<table>` before the HTML is parsed, and the
    /// engine gives it the content of that table.
    DataTable,
    /// Taken out of the flow and placed first in the body.
    Preheader,
    /// Written as an `<img>` before the HTML is parsed.
    Image,
    /// Taken out before anything else and put back as written.
    Raw,
}

/// One component.
pub(crate) struct ComponentDef {
    pub name: Name,
    pub aliases: &'static [Alias],
    pub role: Role,
    /// Makes the output from the element. `None` for a component the engine
    /// handles itself (see its [`Role`]).
    pub render: Option<ComponentFn>,
    /// `"v1"` when Inky v1 has the component too, `"v2"` when it is new.
    pub since: &'static str,
    pub summary: &'static str,
    /// The attributes the component reads, as the catalog lists them.
    pub attributes: &'static [AttributeInfo],
    /// Attributes it reads that the catalog does not list: the v1 name of
    /// an attribute, or a second name for one.
    pub also_reads: &'static [&'static str],
    /// A working example, written with the default tag names.
    pub example: &'static str,
}

impl ComponentDef {
    /// A component whose tag name is a field of [`ComponentNames`].
    const fn new(
        name: fn(&ComponentNames) -> &str,
        since: &'static str,
        summary: &'static str,
        attributes: &'static [AttributeInfo],
        example: &'static str,
    ) -> Self {
        Self::named(Name::Configured(name), since, summary, attributes, example)
    }

    const fn named(
        name: Name,
        since: &'static str,
        summary: &'static str,
        attributes: &'static [AttributeInfo],
        example: &'static str,
    ) -> Self {
        Self {
            name,
            aliases: &[],
            role: Role::Plain,
            render: None,
            since,
            summary,
            attributes,
            also_reads: &[],
            example,
        }
    }

    const fn render(self, render: ComponentFn) -> Self {
        Self {
            render: Some(render),
            ..self
        }
    }

    const fn role(self, role: Role) -> Self {
        Self { role, ..self }
    }

    const fn aliases(self, aliases: &'static [Alias]) -> Self {
        Self { aliases, ..self }
    }

    const fn also_reads(self, also_reads: &'static [&'static str]) -> Self {
        Self { also_reads, ..self }
    }

    /// True when the component uses the attribute itself. Every other
    /// attribute of the element is copied to the output.
    pub(crate) fn reads(&self, attribute: &str) -> bool {
        attribute == CLASS.name
            || self
                .attributes
                .iter()
                .any(|a| a.name == attribute && !a.kept)
            || self.also_reads.contains(&attribute)
    }

    /// The tag name, as configured.
    pub(crate) fn tag<'a>(&self, names: &'a ComponentNames) -> &'a str {
        self.name.get(names)
    }

    /// The other names of the tag, as configured. A name that is also the
    /// tag name is left out.
    pub(crate) fn alias_names<'a>(&self, names: &'a ComponentNames) -> Vec<&'a str> {
        let tag = self.tag(names);
        let mut found: Vec<&str> = Vec::new();
        for alias in self.aliases {
            let name = alias.name.get(names);
            if name != tag && !found.contains(&name) {
                found.push(name);
            }
        }
        found
    }
}

/// Every component, in the order of the component reference.
pub(crate) static COMPONENTS: &[ComponentDef] = &[
    ComponentDef::new(
        |c| &c.page,
        "v2",
        "The table around the whole email: as wide as the window, with the background of the page and the content in the center. Write it once, in the body of the layout.",
        &[CLASS],
        "<page>\n  <container>\n    <row>\n      <column>Content</column>\n    </row>\n  </container>\n</page>",
    )
    .render(|el, _| page::make_page(el))
    .role(Role::Page),
    ComponentDef::new(
        |c| &c.container,
        "v1",
        "The centered, fixed-width body of the email. Rows go inside it.",
        &[CLASS],
        "<container>\n  <row>\n    <column>Content</column>\n  </row>\n</container>",
    )
    .render(|el, ctx| container::make_container(el, ctx.config))
    .also_reads(&["align"]),
    ComponentDef::new(
        |c| &c.row,
        "v1",
        "A horizontal band of columns. Add class=\"collapse\" to remove the gutters.",
        &[attr(
            "class",
            "Extra CSS classes, kept on the output. The class `collapse` removes the gutters between the columns.",
        )],
        "<row>\n  <column sm=\"12\" lg=\"6\">Left</column>\n  <column sm=\"12\" lg=\"6\">Right</column>\n</row>",
    )
    .render(|el, ctx| row::make_row(el, ctx.config)),
    ComponentDef::new(
        |c| &c.columns,
        "v1",
        "A column of a row. The sizes of the columns in a row add up to the grid (12 by default).",
        &[
            attr_default(
                "sm",
                "12",
                "Columns it spans on a small screen. v1 name: `small`.",
            ),
            attr_default(
                "lg",
                "an equal share of the row",
                "Columns it spans on a large screen. v1 name: `large`.",
            ),
            attr_default(
                "valign",
                "top",
                "Where the content is in a column that is shorter than the one beside it.",
            )
            .values(&["top", "middle", "bottom"])
            .kept(),
            attr(
                "no-expander",
                "Leave out the expander cell of a full-width column (bare attribute).",
            ).bare(),
            attr("background", "The address of a background image."),
            attr(
                "bg-color",
                "A background color. With an image, it shows where the image does not.",
            )
            .color(),
            attr(
                "bg-width",
                "The width of the content of the column in pixels. With it, Outlook for Windows gets the background image as VML; without it, Outlook for Windows shows `bg-color`.",
            ),
            attr(
                "class",
                "Extra CSS classes, kept on the output. The class `large-offset-N` moves the column N grid columns to the right.",
            ),
        ],
        "<row>\n  <column sm=\"12\" lg=\"4\">One third</column>\n  <column sm=\"12\" lg=\"8\">Two thirds</column>\n</row>",
    )
    .render(column::make_column)
    .role(Role::Column)
    .aliases(&[Alias {
        name: Name::Fixed("columns"),
        render: None,
    }])
    .also_reads(&["small", "large"]),
    ComponentDef::new(
        |c| &c.wrapper,
        "v1",
        "A full-width band around a container, for a background that runs edge to edge.",
        &[
            attr(
                "background",
                "The address of a background image. Outlook for Windows gets it as VML.",
            ),
            attr(
                "bg-color",
                "A background color. With an image, it shows where the image does not.",
            )
            .color(),
            CLASS,
        ],
        "<wrapper class=\"header\">\n  <container>\n    <row>\n      <column>Header</column>\n    </row>\n  </container>\n</wrapper>",
    )
    .render(|el, ctx| wrapper::make_wrapper(el, ctx.config))
    .also_reads(&["align"]),
    ComponentDef::new(
        |c| &c.block_grid,
        "v1",
        "A grid of equal cells. Each cell is a <td>.",
        &[attr("up", "The number of cells in a row."), CLASS],
        "<block-grid up=\"3\">\n  <td>One</td>\n  <td>Two</td>\n  <td>Three</td>\n</block-grid>",
    )
    .render(|el, ctx| block_grid::make_block_grid(el, ctx.config))
    .role(Role::BlockGrid),
    ComponentDef::new(
        |c| &c.button,
        "v1",
        "A link that looks like a button. It needs an href.",
        &[
            attr("href", "The address the button opens."),
            attr("target", "The link target, such as `_blank`."),
            attr_default("size", "md", "The size of the button.")
                .values(SIZES)
                .older_values(OLDER_SIZES),
            attr("color", "A color of the theme. Without it the button is primary.")
                .values(THEME_COLORS),
            attr("expand", "Full width (bare attribute).").bare(),
            attr("hollow", "Outline style (bare attribute).").bare(),
            attr(
                "bulletproof",
                "Add VML so that Outlook shows the shape and the color (bare attribute).",
            ).bare(),
            attr_default(
                "bg-color",
                "#006bbb",
                "Background color of a bulletproof button.",
            )
            .color(),
            attr_default(
                "text-color",
                "#ffffff",
                "Text color of a bulletproof button.",
            )
            .color(),
            attr_default("width", "200", "Width in pixels of a bulletproof button."),
            attr_default("height", "40", "Height in pixels of a bulletproof button."),
            attr_default(
                "radius",
                "0",
                "Corner radius in pixels of a bulletproof button in Outlook for Windows. \
                 The other clients take the variable $button-radius.",
            ),
            CLASS,
        ],
        "<button href=\"https://example.com\" size=\"lg\">View your order</button>",
    )
    .render(|el, ctx| button::make_button(el, ctx.config))
    .also_reads(&["expanded"]),
    ComponentDef::new(
        |c| &c.spacer,
        "v1",
        "Vertical space.",
        &[
            attr_default("height", "16", "Height in pixels. v1 name: `size`."),
            attr("sm", "Height on a small screen. v1 name: `size-sm`."),
            attr("lg", "Height on a large screen. v1 name: `size-lg`."),
            CLASS,
        ],
        "<spacer height=\"24\"></spacer>",
    )
    .render(|el, _| spacer::make_spacer(el))
    .also_reads(&["size", "size-sm", "size-lg"]),
    ComponentDef::new(
        |c| &c.divider,
        "v2",
        "A horizontal line between two parts of the email, with space above and below it.",
        &[
            attr_default(
                "spacing",
                "20",
                "The space above and below the line, in pixels. `0` gives the line alone.",
            ),
            attr(
                "class",
                "Extra CSS classes, kept on the output. The class `dotted` or `dashed` changes the line.",
            ),
        ],
        "<divider></divider>",
    )
    .render(|el, _| divider::make_divider(el))
    .aliases(&[
        Alias {
            name: Name::Configured(|c| &c.h_line),
            render: Some(|el, _| divider::make_h_line(el)),
        },
        // A mail body that comes from Markdown has `<hr>`.
        Alias {
            name: Name::Fixed("hr"),
            render: None,
        },
    ]),
    ComponentDef::new(
        |c| &c.callout,
        "v1",
        "A bordered box that sets a message apart.",
        &[
            attr("color", "A color of the theme. Without it the callout is plain.")
                .values(THEME_COLORS),
            CLASS,
        ],
        "<callout color=\"primary\">Your order has shipped.</callout>",
    )
    .render(|el, _| callout::make_callout(el)),
    ComponentDef::new(
        |c| &c.menu,
        "v1",
        "A row or a column of links. Each link is an <item>.",
        &[
            attr_default("direction", "horizontal", "`vertical` for a column of links.")
                .values(&["horizontal", "vertical"]),
            attr("align", "`center` to center the menu."),
            CLASS,
        ],
        "<menu align=\"center\">\n  <item href=\"https://example.com/shop\">Shop</item>\n  <item href=\"https://example.com/help\">Help</item>\n</menu>",
    )
    .render(|el, _| menu::make_menu(el))
    .role(Role::Menu),
    ComponentDef::new(
        |c| &c.menu_item,
        "v1",
        "One link of a <menu>.",
        &[
            attr("href", "The address the link opens."),
            attr("target", "The link target, such as `_blank`."),
            CLASS,
        ],
        "<menu>\n  <item href=\"https://example.com/shop\">Shop</item>\n</menu>",
    )
    .render(menu::make_menu_item),
    ComponentDef::new(
        |c| &c.center,
        "v1",
        "Centers what is inside it.",
        &[],
        "<center>\n  <button href=\"https://example.com\">Centered</button>\n</center>",
    )
    .role(Role::Center),
    ComponentDef::new(
        |c| &c.image,
        "v2",
        "An image that fits its column and never grows past its width.",
        &[
            attr("src", "The image address."),
            attr(
                "alt",
                "The text shown when the image is not. Every image needs one.",
            ),
            attr("width", "Width in pixels."),
            attr(
                "retina",
                "Show at half the width, for an image made at double size (bare attribute).",
            ).bare(),
            CLASS,
        ],
        "<image src=\"https://example.com/photo.jpg\" alt=\"Our new store\" width=\"560\">",
    )
    .role(Role::Image),
    ComponentDef::named(
        Name::Fixed("raw"),
        "v1",
        "Keeps what is inside it exactly as written. Use it for a standard HTML element that is also a component, such as a plain <blockquote>.",
        &[],
        "<raw><blockquote>A plain HTML quote, not the Inky component.</blockquote></raw>",
    )
    .role(Role::Raw),
    ComponentDef::new(
        |c| &c.video,
        "v2",
        "A video with a poster image. Clients that cannot play video show the poster as a link.",
        &[
            attr("src", "The address of the video file (mp4)."),
            attr("poster", "The address of the poster image."),
            attr_default("href", "the src", "Where the poster links to."),
            attr_default("width", "600", "Width in pixels."),
            attr_default("alt", "Video", "Alt text of the poster image."),
        ],
        "<video src=\"https://example.com/tour.mp4\" poster=\"https://example.com/tour.jpg\" alt=\"A tour of the store\"></video>",
    )
    .render(|el, _| video::make_video(el)),
    ComponentDef::new(
        |c| &c.hero,
        "v2",
        "A block with a background image and content on top of it.",
        &[
            attr("background", "The address of the background image."),
            attr(
                "bg-color",
                "A background color. It shows where the image does not, and when images are turned off.",
            )
            .color(),
            attr_default("width", "600", "Width in pixels."),
            attr_default("height", "400", "Height in pixels."),
            CLASS,
        ],
        "<hero background=\"https://example.com/hero.jpg\" height=\"300\">\n  <h1>Summer sale</h1>\n</hero>",
    )
    .render(|el, _| hero::make_hero(el)),
    ComponentDef::new(
        |c| &c.social,
        "v2",
        "A row of links to social profiles. Each link is a <social-link>.",
        &[
            attr_default("align", "center", "The side the links are on.").values(SIDES),
            CLASS,
        ],
        "<social>\n  <social-link platform=\"mastodon\" href=\"https://example.social/@shop\">Mastodon</social-link>\n</social>",
    )
    .render(|el, _| social::make_social(el)),
    ComponentDef::new(
        |c| &c.social_link,
        "v2",
        "One link of a <social> row, in the color of its platform.",
        &[
            attr(
                "platform",
                "facebook, twitter, x, instagram, linkedin, youtube, github, tiktok, reddit, behance, pinterest, snapchat, threads, mastodon, bluesky, discord, whatsapp, telegram or dribbble.",
            ),
            attr_default("href", "#", "The address of the profile."),
            attr("icon", "The address of an icon image to show."),
            attr_default("color", "the color of the platform", "The link color.").color(),
        ],
        "<social>\n  <social-link platform=\"github\" href=\"https://github.com/example\">GitHub</social-link>\n</social>",
    )
    .render(|el, _| social::make_social_link(el)),
    ComponentDef::new(
        |c| &c.card,
        "v2",
        "A bordered box with an optional image and title above its content.",
        &[
            attr("image", "The address of the image at the top."),
            attr("title", "The title."),
            attr("href", "The address the image links to."),
            CLASS,
        ],
        "<card title=\"New arrivals\" image=\"https://example.com/new.jpg\" href=\"https://example.com/new\">\n  <p>See what came in this week.</p>\n</card>",
    )
    .render(|el, _| card::make_card(el)),
    ComponentDef::new(
        |c| &c.alert,
        "v2",
        "A notice banner in the color of its type.",
        &[
            attr_default(
                "type",
                "primary",
                "What the notice is, as a color of the theme: primary for news, success for done, warning for careful, alert for wrong.",
            )
            .values(&["primary", "success", "warning", "alert"])
            .older_values(&[("info", "primary"), ("error", "alert")]),
            attr_default("color", "the color of the type", "The background color.").color(),
            CLASS,
        ],
        "<alert type=\"warning\">Your card expires this month.</alert>",
    )
    .render(|el, _| alert::make_alert(el)),
    ComponentDef::new(
        |c| &c.badge,
        "v2",
        "A small pill label, for a status or a tag.",
        &[
            attr_default(
                "color",
                "#333333",
                "The background color. Without it, the variable $badge-background.",
            )
            .color(),
            attr_default(
                "text-color",
                "#fefefe",
                "The text color. Without it, the variable $badge-color.",
            )
            .color(),
            CLASS,
        ],
        "<badge color=\"#c0392b\">New</badge>",
    )
    .render(|el, _| badge::make_badge(el)),
    ComponentDef::new(
        |c| &c.code_box,
        "v2",
        "A box for a code that the reader types or copies: a one-time code, a license key, a coupon. The code is in a monospace font and never breaks with a hyphen.",
        &[
            attr_default("align", "center", "The side the code is on.").values(SIDES),
            attr(
                "size",
                "For a long value that the reader copies: a smaller font with no extra space between the characters.",
            )
            .values(&["sm"])
            .older_values(&[("small", "sm")]),
            attr_default(
                "color",
                "primary",
                "A color of the theme. The background is a light tint of it.",
            )
            .values(THEME_COLORS),
            attr_default(
                "spacing",
                "16",
                "The space below the box, in pixels. `0` gives none.",
            ),
            CLASS,
        ],
        "<code-box>482 913</code-box>",
    )
    .render(|el, _| code_box::make_code_box(el)),
    ComponentDef::new(
        |c| &c.data_table,
        "v2",
        "A table that is a table: the lines of an order, a list of records. Write the rows and cells as HTML (<tr>, <th>, <td>).",
        &[
            attr(
                "striped",
                "A background on every second row (bare attribute).",
            ).bare(),
            attr_default(
                "spacing",
                "16",
                "The space below the table, in pixels. `0` gives none.",
            ),
            CLASS,
        ],
        "<data-table>\n  <thead>\n    <tr><th>Item</th><th class=\"text-right\">Price</th></tr>\n  </thead>\n  <tbody>\n    <tr><td>Widget</td><td class=\"text-right\">$4.00</td></tr>\n  </tbody>\n</data-table>",
    )
    .render(|el, _| data_table::make_data_table(el))
    .role(Role::DataTable),
    ComponentDef::new(
        |c| &c.accordion,
        "v2",
        "Sections that open and close in the clients that support it, and stay open in the others. Each section is an <accordion-item>.",
        &[CLASS],
        "<accordion>\n  <accordion-item title=\"Shipping\">Orders ship in two days.</accordion-item>\n</accordion>",
    )
    .render(|el, _| accordion::make_accordion(el)),
    ComponentDef::new(
        |c| &c.accordion_item,
        "v2",
        "One section of an <accordion>.",
        &[
            attr_default("title", "Untitled", "The title of the section."),
            CLASS,
        ],
        "<accordion>\n  <accordion-item title=\"Returns\">Send it back within 30 days.</accordion-item>\n</accordion>",
    )
    .render(|el, _| accordion::make_accordion_item(el)),
    ComponentDef::new(
        |c| &c.blockquote,
        "v2",
        "A quote with a rule on its left and an optional author line.",
        &[
            attr("author", "The name shown under the quote."),
            attr(
                "cite",
                "The address of the source: it makes the author a link. A `cite` that is not an address is used as the author.",
            ),
            attr_default(
                "color",
                "#cacaca",
                "The color of the rule. Without it, the color in the variable $blockquote-border.",
            )
            .color(),
            attr(
                "background",
                "A background color; the quote then gets padding on every side.",
            )
            .color(),
            CLASS,
        ],
        "<blockquote author=\"Ada Lovelace\" cite=\"https://example.com/notes\">\n  <p>The engine weaves algebraic patterns.</p>\n</blockquote>",
    )
    .render(|el, _| blockquote::make_blockquote(el)),
    ComponentDef::new(
        |c| &c.outlook,
        "v2",
        "Content that only Outlook on Windows shows.",
        &[],
        "<outlook>\n  <p>You are reading this in Outlook.</p>\n</outlook>",
    )
    .render(|el, _| outlook::make_outlook(el)),
    ComponentDef::new(
        |c| &c.not_outlook,
        "v2",
        "Content that every client shows except Outlook on Windows.",
        &[],
        "<not-outlook>\n  <p>A layout that Outlook cannot show.</p>\n</not-outlook>",
    )
    .render(|el, _| outlook::make_not_outlook(el)),
    ComponentDef::new(
        |c| &c.preheader,
        "v2",
        "The preview line an inbox shows next to the subject. Plain text. Inky moves it to the start of the body and hides it; only the first one is used.",
        &[],
        "<preheader>Your order is on its way</preheader>",
    )
    .render(|el, _| preview::make_preview(el))
    .role(Role::Preheader)
    .aliases(&[Alias {
        name: Name::Configured(|c| &c.preview),
        render: None,
    }]),
    ComponentDef::new(
        |c| &c.inky,
        "v1",
        "An octopus. An Easter egg from Inky v1.",
        &[],
        "<inky></inky>",
    )
    .render(|_, _| inky::make_inky()),
];

/// The names the components with `role` go by: each tag and its other
/// names, as configured.
pub(crate) fn names_of(role: Role, names: &ComponentNames) -> Vec<&str> {
    let mut found = Vec::new();
    for def in COMPONENTS.iter().filter(|def| def.role == role) {
        push_names(def, names, &mut found);
    }
    found
}

/// Every name the HTML parser meets as an element, each one once. `<image>`
/// and `<raw>` are not in it: they are gone before the HTML is parsed.
pub(crate) fn parsed_tags(names: &ComponentNames) -> Vec<&str> {
    let mut found = Vec::new();
    for def in COMPONENTS
        .iter()
        .filter(|def| !matches!(def.role, Role::Image | Role::Raw))
    {
        push_names(def, names, &mut found);
    }
    found
}

fn push_names<'a>(def: &ComponentDef, names: &'a ComponentNames, found: &mut Vec<&'a str>) {
    for name in std::iter::once(def.tag(names)).chain(def.alias_names(names)) {
        if !found.contains(&name) {
            found.push(name);
        }
    }
}

/// What a tag name stands for in one configuration.
#[derive(Clone, Copy)]
pub(crate) struct Found {
    pub def: &'static ComponentDef,
    /// The render function of this name.
    pub render: Option<ComponentFn>,
}

/// The components of one configuration, by tag name. Built once for an
/// [`Inky`](crate::Inky), so that the renderer looks a name up without
/// reading the configuration again.
pub(crate) struct Registry {
    by_tag: HashMap<String, Found>,
}

impl Registry {
    pub(crate) fn new(names: &ComponentNames) -> Self {
        let mut by_tag = HashMap::new();
        // A tag name wins over the other name of another component.
        for def in COMPONENTS {
            by_tag.entry(def.tag(names).to_string()).or_insert(Found {
                def,
                render: def.render,
            });
        }
        for def in COMPONENTS {
            for alias in def.aliases {
                by_tag
                    .entry(alias.name.get(names).to_string())
                    .or_insert(Found {
                        def,
                        render: alias.render.or(def.render),
                    });
            }
        }
        Self { by_tag }
    }

    pub(crate) fn get(&self, tag: &str) -> Option<Found> {
        self.by_tag.get(tag).copied()
    }

    /// True when `tag` is a name of a component with `role`.
    pub(crate) fn is(&self, tag: &str, role: Role) -> bool {
        self.by_tag.get(tag).is_some_and(|f| f.def.role == role)
    }
}
