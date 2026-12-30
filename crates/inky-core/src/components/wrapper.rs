use super::helpers::{author_align, build_classes, Background};
use super::El;
use crate::config::{Config, OutputMode};

/// The rectangle of the VML is as wide as the window: a wrapper is a band
/// from edge to edge. Its height follows its content.
const VML_SHAPE: &str = "mso-width-percent:1000;";

pub fn make_wrapper(el: &El, config: &Config) -> String {
    let attrs = el.attrs();
    let classes = build_classes("wrapper", el);
    let inner = el.inner();
    let background = Background::of(el);

    match config.output_mode {
        OutputMode::Table => {
            let align = author_align(el);
            format!(
                r#"<table role="presentation" cellpadding="0" cellspacing="0"{} class="{}" align="{}"><tbody><tr><td class="wrapper-inner"{}>{}</td></tr></tbody></table>"#,
                attrs,
                classes,
                align,
                background.cell_attrs(),
                background.cell_content(inner, Some(VML_SHAPE))
            )
        }
        OutputMode::Hybrid => {
            // Outlook reads the table in the comments, so the color and
            // the VML are there. The other clients read the `<div>`.
            let (vml_open, vml_close) = background.vml_in_comment(Some(VML_SHAPE));
            format!(
                r#"<!--[if mso]><table role="presentation" cellpadding="0" cellspacing="0" align="center"{} class="{}"><tr><td class="wrapper-inner"{}>{}<![endif]--><div class="{}" style="width:100%;{}">{}</div><!--[if mso]>{}</td></tr></table><![endif]-->"#,
                attrs,
                classes,
                background.bgcolor_attr(),
                vml_open,
                classes,
                background.css(),
                inner,
                vml_close
            )
        }
    }
}
