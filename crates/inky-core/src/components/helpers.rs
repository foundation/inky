use super::El;

/// The `align` the author gave a centered component, or `center`.
pub fn author_align(el: &El) -> String {
    el.attr("align")
        .filter(|align| !align.is_empty())
        .unwrap_or_else(|| "center".to_string())
}

/// An attribute that is a number of pixels: `8` or `8px`. A value that is
/// not a whole number gives the default.
pub fn pixels(el: &El, name: &str, default: u32) -> u32 {
    el.css_attr(name)
        .and_then(|value| {
            let value = value.trim();
            value
                .strip_suffix("px")
                .unwrap_or(value)
                .trim()
                .parse()
                .ok()
        })
        .unwrap_or(default)
}

/// A row of space in the table of a component. The height is written on
/// the cell, as `<spacer>` does: mail clients keep the height of a row with
/// any stylesheet and with none, which is not so for a margin. A height of
/// 0 gives no row.
pub fn space_row(class: &str, height: u32) -> String {
    if height == 0 {
        return String::new();
    }
    format!(
        r#"<tr><td class="{class}" height="{height}" style="font-size:{height}px;line-height:{height}px;">&nbsp;</td></tr>"#
    )
}

/// Space below a component whose table is the author's own rows, so that
/// it cannot take a row of space: the table that `<spacer>` writes. A
/// height of 0 gives none.
pub fn space_table(height: u32) -> String {
    if height == 0 {
        return String::new();
    }
    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0" class="spacer" aria-hidden="true"><tbody><tr><td height="{height}" style="font-size:{height}px;line-height:{height}px;">&nbsp;</td></tr></tbody></table>"#
    )
}

/// Build a class string from a base class and element classes.
pub fn build_classes(base: &str, el: &El) -> String {
    let mut classes = vec![base.to_string()];
    classes.extend(el.classes());
    classes.join(" ")
}

/// A background image, a color behind it, or both, as the author gave them
/// in `background` and `bg-color`.
///
/// Every mail client but Outlook for Windows shows a CSS background image.
/// Outlook for Windows gets the image as VML.
pub struct Background {
    /// The address of the image, encoded for HTML.
    pub image: Option<String>,
    /// The color, as one CSS value.
    pub color: Option<String>,
}

impl Background {
    pub fn of(el: &El) -> Self {
        let filled = |value: &String| !value.trim().is_empty();
        Self {
            image: el.attr("background").filter(filled),
            color: el.css_attr("bg-color").filter(filled),
        }
    }

    pub fn is_none(&self) -> bool {
        self.image.is_none() && self.color.is_none()
    }

    /// The declarations for a `style` attribute. Each ends with `;`.
    ///
    /// The image is written twice. The shorthand comes first: the Gmail
    /// apps do not read `background-size` for an account that is not
    /// Google's, but they read the size in the shorthand. The long
    /// properties come after it: Yahoo and AOL do not read the size in the
    /// shorthand.
    pub fn css(&self) -> String {
        let color = self.color.as_deref();
        let mut css = String::new();
        if let Some(image) = &self.image {
            let url = crate::attrs::css_url(image);
            let behind = color.map(|color| format!("{color} ")).unwrap_or_default();
            css.push_str(&format!(
                "background: {behind}url('{url}') center center / cover no-repeat;"
            ));
            if let Some(color) = color {
                css.push_str(&format!(" background-color: {color};"));
            }
            css.push_str(&format!(
                " background-image: url('{url}'); background-position: center center; background-repeat: no-repeat; background-size: cover;"
            ));
        } else if let Some(color) = color {
            css.push_str(&format!("background-color: {color};"));
        }
        css
    }

    /// ` bgcolor="..."`, for the clients that do not read the style.
    pub fn bgcolor_attr(&self) -> String {
        self.color
            .as_deref()
            .map(|color| format!(r#" bgcolor="{color}""#))
            .unwrap_or_default()
    }

    /// The VML that shows the image in Outlook for Windows, up to the
    /// content. `shape` is the style of the rectangle: its size.
    pub fn vml_open(&self, shape: &str) -> String {
        let image = self.image.as_deref().unwrap_or_default();
        let color = self
            .color
            .as_deref()
            .map(|color| format!(r#" color="{color}""#))
            .unwrap_or_default();
        format!(
            "<v:rect xmlns:v=\"urn:schemas-microsoft-com:vml\" fill=\"true\" stroke=\"false\" style=\"{shape}\">\n<v:fill type=\"frame\" src=\"{image}\"{color} />\n<v:textbox style=\"mso-fit-shape-to-text:true\" inset=\"0,0,0,0\">\n"
        )
    }

    /// The VML after the content.
    pub const VML_CLOSE: &'static str = "</v:textbox>\n</v:rect>\n";

    /// The attributes of a table cell that has the background: the image
    /// and the color for the clients that read attributes, and the style
    /// for the others. Empty without a background.
    pub fn cell_attrs(&self) -> String {
        if self.is_none() {
            return String::new();
        }
        // The order is the one of the known pattern for a background in
        // a table cell: image, color, alignment, style.
        let (image, valign) = match self.image.as_deref() {
            Some(image) => (format!(r#" background="{image}""#), r#" valign="top""#),
            None => (String::new(), ""),
        };
        format!(
            r#"{image}{}{valign} style="{}""#,
            self.bgcolor_attr(),
            self.css()
        )
    }

    /// The content of a table cell that has the background. With an image
    /// and a `shape`, the content is inside the VML that shows the image
    /// in Outlook for Windows. Without, it is `inner` as it is.
    pub fn cell_content(&self, inner: &str, shape: Option<&str>) -> String {
        match (self.image.is_some(), shape) {
            (true, Some(shape)) => format!(
                "\n<!--[if mso]>\n{}<![endif]-->\n<div>{inner}</div>\n<!--[if mso]>\n{}<![endif]-->\n",
                self.vml_open(shape),
                Self::VML_CLOSE
            ),
            _ => inner.to_string(),
        }
    }

    /// The VML for inside a comment that Outlook reads already, as the
    /// table of the hybrid output: what opens it and what closes it.
    pub fn vml_in_comment(&self, shape: Option<&str>) -> (String, String) {
        match (self.image.is_some(), shape) {
            (true, Some(shape)) => (
                format!("\n{}", self.vml_open(shape)),
                format!("\n{}", Self::VML_CLOSE),
            ),
            _ => (String::new(), String::new()),
        }
    }
}
