use super::helpers::{author_align, build_classes};
use super::El;
use crate::config::{Config, OutputMode};

pub fn make_container(el: &El, config: &Config) -> String {
    let attrs = el.attrs();
    let classes = build_classes("container", el);
    let inner = el.inner();

    match config.output_mode {
        OutputMode::Table => {
            // The container reads `align`, so it is not in `attrs`: the
            // author's value is written here.
            let align = author_align(el);
            format!(
                r#"<table role="presentation" cellpadding="0" cellspacing="0"{} align="{}" class="{}"><tbody><tr><td class="container-inner">{}</td></tr></tbody></table>"#,
                attrs, align, classes, inner
            )
        }
        OutputMode::Hybrid => {
            format!(
                r#"<!--[if mso]><table role="presentation" cellpadding="0" cellspacing="0" width="580" align="center"><tr><td><![endif]--><div{} class="{}" style="max-width:580px;margin:0 auto;">{}</div><!--[if mso]></td></tr></table><![endif]-->"#,
                attrs, classes, inner
            )
        }
    }
}
