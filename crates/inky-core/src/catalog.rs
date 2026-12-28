//! The list of Inky components: what each one is for, its attributes and a
//! working example. Tools and agents read it to learn the language without
//! reading the documentation (`inky components --json`, `Inky::components()`
//! in the bindings).

use crate::config::Config;

/// One attribute of a component.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct AttributeInfo {
    pub name: &'static str,
    /// The value used when the attribute is left out, if there is one.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub default: Option<&'static str>,
    pub description: &'static str,
}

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

const fn attr(name: &'static str, description: &'static str) -> AttributeInfo {
    AttributeInfo {
        name,
        default: None,
        description,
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
    }
}

const CLASS: AttributeInfo = attr("class", "Extra CSS classes, kept on the output.");

struct Entry {
    summary: &'static str,
    since: &'static str,
    aliases: Vec<String>,
    attributes: Vec<AttributeInfo>,
    example: &'static str,
}

fn entry(
    since: &'static str,
    summary: &'static str,
    attributes: &[AttributeInfo],
    example: &'static str,
) -> Entry {
    Entry {
        summary,
        since,
        aliases: Vec::new(),
        attributes: attributes.to_vec(),
        example,
    }
}

/// Every component, in the order of the component reference.
pub fn components(config: &Config) -> Vec<ComponentInfo> {
    let c = &config.components;
    let entries: Vec<(&str, Entry)> = vec![
        (
            c.container.as_str(),
            entry(
                "v1",
                "The centered, fixed-width body of the email. Rows go inside it.",
                &[CLASS],
                "<container>\n  <row>\n    <column>Content</column>\n  </row>\n</container>",
            ),
        ),
        (
            c.row.as_str(),
            entry(
                "v1",
                "A horizontal band of columns. Add class=\"collapse\" to remove the gutters.",
                &[CLASS],
                "<row>\n  <column sm=\"12\" lg=\"6\">Left</column>\n  <column sm=\"12\" lg=\"6\">Right</column>\n</row>",
            ),
        ),
        (
            c.columns.as_str(),
            Entry {
                aliases: vec!["columns".to_string()],
                ..entry(
                    "v1",
                    "A column of a row. The sizes of the columns in a row add up to the grid (12 by default).",
                    &[
                        attr_default(
                            "sm",
                            "12",
                            "Columns it spans on a small screen. v1 name: small.",
                        ),
                        attr_default(
                            "lg",
                            "an equal share of the row",
                            "Columns it spans on a large screen. v1 name: large.",
                        ),
                        attr(
                            "no-expander",
                            "Leave out the expander cell of a full-width column (bare attribute).",
                        ),
                        CLASS,
                    ],
                    "<row>\n  <column sm=\"12\" lg=\"4\">One third</column>\n  <column sm=\"12\" lg=\"8\">Two thirds</column>\n</row>",
                )
            },
        ),
        (
            c.wrapper.as_str(),
            entry(
                "v1",
                "A full-width band around a container, for a background that runs edge to edge.",
                &[CLASS],
                "<wrapper class=\"header\">\n  <container>\n    <row>\n      <column>Header</column>\n    </row>\n  </container>\n</wrapper>",
            ),
        ),
        (
            c.block_grid.as_str(),
            entry(
                "v1",
                "A grid of equal cells. Each cell is a <td>.",
                &[attr("up", "The number of cells in a row."), CLASS],
                "<block-grid up=\"3\">\n  <td>One</td>\n  <td>Two</td>\n  <td>Three</td>\n</block-grid>",
            ),
        ),
        (
            c.button.as_str(),
            entry(
                "v1",
                "A link that looks like a button. It needs an href.",
                &[
                    attr("href", "The address the button opens."),
                    attr("target", "The link target, such as _blank."),
                    attr("size", "tiny, small or large."),
                    attr("color", "primary, secondary, success, alert or warning."),
                    attr("expand", "Full width (bare attribute)."),
                    attr("radius", "Rounded corners (bare attribute)."),
                    attr("rounded", "Pill shape (bare attribute)."),
                    attr("hollow", "Outline style (bare attribute)."),
                    attr(
                        "bulletproof",
                        "Add VML so that Outlook shows the shape and the color (bare attribute).",
                    ),
                    attr_default(
                        "bg-color",
                        "#1a73b5",
                        "Background color of a bulletproof button.",
                    ),
                    attr_default(
                        "text-color",
                        "#ffffff",
                        "Text color of a bulletproof button.",
                    ),
                    attr_default("width", "200", "Width in pixels of a bulletproof button."),
                    attr_default("height", "40", "Height in pixels of a bulletproof button."),
                    CLASS,
                ],
                "<button href=\"https://example.com\" size=\"large\">View your order</button>",
            ),
        ),
        (
            c.spacer.as_str(),
            entry(
                "v1",
                "Vertical space.",
                &[
                    attr_default("height", "16", "Height in pixels. v1 name: size."),
                    attr("sm", "Height on a small screen. v1 name: size-sm."),
                    attr("lg", "Height on a large screen. v1 name: size-lg."),
                    CLASS,
                ],
                "<spacer height=\"24\"></spacer>",
            ),
        ),
        (
            c.divider.as_str(),
            Entry {
                aliases: vec!["h-line".to_string()],
                ..entry(
                    "v2",
                    "A horizontal line between two parts of the email.",
                    &[CLASS],
                    "<divider></divider>",
                )
            },
        ),
        (
            c.callout.as_str(),
            entry(
                "v1",
                "A bordered box that sets a message apart.",
                &[
                    attr("color", "primary, secondary, success, alert or warning."),
                    CLASS,
                ],
                "<callout color=\"primary\">Your order has shipped.</callout>",
            ),
        ),
        (
            c.menu.as_str(),
            entry(
                "v1",
                "A row or a column of links. Each link is an <item>.",
                &[
                    attr("direction", "vertical for a column of links."),
                    attr("align", "center to center the menu."),
                    CLASS,
                ],
                "<menu align=\"center\">\n  <item href=\"https://example.com/shop\">Shop</item>\n  <item href=\"https://example.com/help\">Help</item>\n</menu>",
            ),
        ),
        (
            c.menu_item.as_str(),
            entry(
                "v1",
                "One link of a <menu>.",
                &[
                    attr("href", "The address the link opens."),
                    attr("target", "The link target, such as _blank."),
                    CLASS,
                ],
                "<menu>\n  <item href=\"https://example.com/shop\">Shop</item>\n</menu>",
            ),
        ),
        (
            c.center.as_str(),
            entry(
                "v1",
                "Centers what is inside it.",
                &[],
                "<center>\n  <button href=\"https://example.com\">Centered</button>\n</center>",
            ),
        ),
        (
            c.image.as_str(),
            entry(
                "v2",
                "An image that fits its column and never grows past its width.",
                &[
                    attr("src", "The image address."),
                    attr("alt", "The text shown when the image is not."),
                    attr("width", "Width in pixels."),
                    attr(
                        "retina",
                        "Show at half the width, for an image made at double size (bare attribute).",
                    ),
                    CLASS,
                ],
                "<image src=\"https://example.com/photo.jpg\" alt=\"Our new store\" width=\"560\">",
            ),
        ),
        (
            "raw",
            entry(
                "v1",
                "Keeps what is inside it exactly as written. Use it for a standard HTML element that is also a component, such as a plain <blockquote>.",
                &[],
                "<raw><blockquote>A plain HTML quote, not the Inky component.</blockquote></raw>",
            ),
        ),
        (
            c.video.as_str(),
            entry(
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
            ),
        ),
        (
            c.hero.as_str(),
            entry(
                "v2",
                "A block with a background image and content on top of it.",
                &[
                    attr("background", "The address of the background image."),
                    attr_default("width", "600", "Width in pixels."),
                    attr_default("height", "400", "Height in pixels."),
                    CLASS,
                ],
                "<hero background=\"https://example.com/hero.jpg\" height=\"300\">\n  <h1>Summer sale</h1>\n</hero>",
            ),
        ),
        (
            c.social.as_str(),
            entry(
                "v2",
                "A row of links to social profiles. Each link is a <social-link>.",
                &[
                    attr_default("align", "center", "Horizontal alignment."),
                    CLASS,
                ],
                "<social>\n  <social-link platform=\"mastodon\" href=\"https://example.social/@shop\">Mastodon</social-link>\n</social>",
            ),
        ),
        (
            c.social_link.as_str(),
            entry(
                "v2",
                "One link of a <social> row, in the color of its platform.",
                &[
                    attr(
                        "platform",
                        "facebook, twitter, x, instagram, linkedin, youtube, github, tiktok, reddit, behance, pinterest, snapchat, threads, mastodon, bluesky, discord, whatsapp, telegram or dribbble.",
                    ),
                    attr_default("href", "#", "The address of the profile."),
                    attr("icon", "The address of an icon image to show."),
                    attr_default("color", "the color of the platform", "The link color."),
                ],
                "<social>\n  <social-link platform=\"github\" href=\"https://github.com/example\">GitHub</social-link>\n</social>",
            ),
        ),
        (
            c.card.as_str(),
            entry(
                "v2",
                "A bordered box with an optional image and title above its content.",
                &[
                    attr("image", "The address of the image at the top."),
                    attr("title", "The title."),
                    attr("href", "The address the image links to."),
                    CLASS,
                ],
                "<card title=\"New arrivals\" image=\"https://example.com/new.jpg\" href=\"https://example.com/new\">\n  <p>See what came in this week.</p>\n</card>",
            ),
        ),
        (
            c.alert.as_str(),
            entry(
                "v2",
                "A notice banner in the color of its type.",
                &[
                    attr_default("type", "info", "info, success, warning or error."),
                    attr_default("color", "the color of the type", "The background color."),
                    CLASS,
                ],
                "<alert type=\"warning\">Your card expires this month.</alert>",
            ),
        ),
        (
            c.badge.as_str(),
            entry(
                "v2",
                "A small pill label, for a status or a tag.",
                &[
                    attr_default("color", "#333333", "The background color."),
                    attr_default("text-color", "#fefefe", "The text color."),
                    CLASS,
                ],
                "<badge color=\"#c0392b\">New</badge>",
            ),
        ),
        (
            c.accordion.as_str(),
            entry(
                "v2",
                "Sections that open and close in the clients that support it, and stay open in the others. Each section is an <accordion-item>.",
                &[CLASS],
                "<accordion>\n  <accordion-item title=\"Shipping\">Orders ship in two days.</accordion-item>\n</accordion>",
            ),
        ),
        (
            c.accordion_item.as_str(),
            entry(
                "v2",
                "One section of an <accordion>.",
                &[
                    attr_default("title", "Untitled", "The title of the section."),
                    CLASS,
                ],
                "<accordion>\n  <accordion-item title=\"Returns\">Send it back within 30 days.</accordion-item>\n</accordion>",
            ),
        ),
        (
            c.blockquote.as_str(),
            entry(
                "v2",
                "A quote with a rule on its left and an optional author line.",
                &[
                    attr("author", "The name shown under the quote."),
                    attr(
                        "cite",
                        "The address of the source: it makes the author a link. A cite that is not an address is used as the author.",
                    ),
                    attr_default("color", "#cacaca", "The color of the rule."),
                    attr(
                        "background",
                        "A background color; the quote then gets padding on every side.",
                    ),
                    CLASS,
                ],
                "<blockquote author=\"Ada Lovelace\" cite=\"https://example.com/notes\">\n  <p>The engine weaves algebraic patterns.</p>\n</blockquote>",
            ),
        ),
        (
            c.outlook.as_str(),
            entry(
                "v2",
                "Content that only Outlook on Windows shows.",
                &[],
                "<outlook>\n  <p>You are reading this in Outlook.</p>\n</outlook>",
            ),
        ),
        (
            c.not_outlook.as_str(),
            entry(
                "v2",
                "Content that every client shows except Outlook on Windows.",
                &[],
                "<not-outlook>\n  <p>A layout that Outlook cannot show.</p>\n</not-outlook>",
            ),
        ),
        (
            c.preheader.as_str(),
            Entry {
                aliases: vec![c.preview.clone()],
                ..entry(
                    "v2",
                    "The preview line an inbox shows next to the subject. Plain text. Inky moves it to the start of the body and hides it; only the first one is used.",
                    &[],
                    "<preheader>Your order is on its way</preheader>",
                )
            },
        ),
        (
            c.inky.as_str(),
            entry(
                "v1",
                "An octopus. An Easter egg from Inky v1.",
                &[],
                "<inky></inky>",
            ),
        ),
    ];

    entries
        .into_iter()
        .map(|(tag, entry)| ComponentInfo {
            tag: tag.to_string(),
            summary: entry.summary,
            since: entry.since,
            aliases: entry.aliases,
            html_element: crate::validate::is_html_element(tag),
            attributes: entry.attributes,
            example: entry.example,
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
