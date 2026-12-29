use super::El;

/// The `align` the author gave a centered component, or `center`.
pub fn author_align(el: &El) -> String {
    el.attr("align")
        .filter(|align| !align.is_empty())
        .unwrap_or_else(|| "center".to_string())
}

/// Build a class string from a base class and element classes.
pub fn build_classes(base: &str, el: &El) -> String {
    let mut classes = vec![base.to_string()];
    classes.extend(el.classes());
    classes.join(" ")
}
