use super::helpers::Background;
use super::{El, RenderCtx, Role};
use crate::config::{Config, OutputMode};

/// Transform a column with explicit position info.
pub fn transform_column_with_position(
    el: &El,
    config: &Config,
    col_count: u32,
    is_first: bool,
    is_last: bool,
) -> String {
    let attrs = el.attrs();
    let inner = el.inner().to_string();
    let mut classes = el.classes();

    let small_size = el
        .attr("sm")
        .or_else(|| el.attr("small"))
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(config.column_count);

    let large_size = el
        .attr("lg")
        .or_else(|| el.attr("large"))
        .and_then(|s| s.parse::<u32>().ok())
        .or_else(|| {
            el.attr("sm")
                .or_else(|| el.attr("small"))
                .and_then(|s| s.parse::<u32>().ok())
        })
        .unwrap_or(config.column_count / col_count);

    classes.push(format!("small-{}", small_size));
    classes.push(format!("large-{}", large_size));
    classes.push("columns".to_string());

    if is_first {
        classes.push("first".to_string());
    }
    if is_last {
        classes.push("last".to_string());
    }

    let attrs_str = if attrs.is_empty() {
        String::new()
    } else {
        attrs
    };

    // The VML that shows a background image in Outlook for Windows needs
    // a width in pixels. Only the stylesheet knows the widths of the
    // grid, so the author gives it.
    let background = Background::of(el);
    let vml_shape = el
        .attr("bg-width")
        .and_then(|width| width.trim().parse::<u32>().ok())
        .filter(|width| *width > 0)
        .map(|width| format!("width:{width}px;"));
    let vml_shape = vml_shape.as_deref();

    match config.output_mode {
        OutputMode::Table => {
            let no_expander = el.attr("no-expander");
            let has_nested_row = inner.contains("class=\"row") || inner.contains("<row");
            let needs_expander = large_size == config.column_count
                && !has_nested_row
                && (no_expander.is_none() || no_expander.as_deref() == Some("false"));

            let expander = if needs_expander {
                "\n<th class=\"expander\" aria-hidden=\"true\"></th>"
            } else {
                ""
            };

            // The background is on the cell of the content. The outer
            // cell has the gutters as padding.
            format!(
                r#"<th class="{}"{}><table role="presentation" cellpadding="0" cellspacing="0"><tbody><tr><th{}>{}</th>{}</tr></tbody></table></th>"#,
                classes.join(" "),
                attrs_str,
                background.cell_attrs(),
                background.cell_content(&inner, vml_shape),
                expander
            )
        }
        OutputMode::Hybrid => {
            let width_pct = (large_size as f64 / config.column_count as f64) * 100.0;
            let width_pct_str = format!("{:.4}", width_pct)
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string();
            let mso_width_pct = width_pct_str.clone();

            let (vml_open, vml_close) = background.vml_in_comment(vml_shape);
            format!(
                r#"<!--[if mso]><td width="{mso_width_pct}%" valign="top"{bgcolor}>{vml_open}<![endif]--><div class="{classes}"{attrs} style="display:inline-block;width:100%;max-width:{width_pct}%;vertical-align:top;{css}">{inner}</div><!--[if mso]>{vml_close}</td><![endif]-->"#,
                mso_width_pct = mso_width_pct,
                bgcolor = background.bgcolor_attr(),
                classes = classes.join(" "),
                attrs = attrs_str,
                width_pct = width_pct_str,
                css = background.css(),
                inner = inner,
            )
        }
    }
}

/// Single column entry point: finds its size and position from the columns
/// next to it.
pub fn make_column(el: &El, ctx: &RenderCtx) -> String {
    let is_column = |node: &ego_tree::NodeRef<scraper::Node>| {
        scraper::ElementRef::wrap(*node)
            .is_some_and(|sibling| ctx.registry.is(sibling.value().name(), Role::Column))
    };
    let before = el.element.prev_siblings().filter(is_column).count();
    let after = el.element.next_siblings().filter(is_column).count();
    transform_column_with_position(
        el,
        ctx.config,
        (before + after + 1) as u32,
        before == 0,
        after == 0,
    )
}
