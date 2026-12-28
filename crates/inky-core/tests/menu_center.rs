//! `inky migrate` rewrites `<center><menu>` to `<menu align="center">`, so
//! both forms must give the same centered menu.

use inky_core::{migrate, Inky};

const V1: &str =
    r##"<center><menu><item href="#a">A</item><item href="#b">B</item></menu></center>"##;
const V2: &str =
    r##"<menu align="center"><item href="#a">A</item><item href="#b">B</item></menu>"##;

#[test]
fn menu_align_center_renders_like_a_menu_inside_center() {
    let inky = Inky::new();
    assert_eq!(inky.transform(V2), inky.transform(V1));
}

#[test]
fn migrating_a_centered_menu_keeps_its_output() {
    let inky = Inky::new();
    let migrated = migrate::migrate(V1).html;
    assert_eq!(migrated, V2);
    assert_eq!(inky.transform(&migrated), inky.transform(V1));
}

#[test]
fn menu_align_center_inside_center_is_not_wrapped_twice() {
    let output = Inky::new().transform(&format!("<center>{V2}</center>"));
    assert_eq!(output.matches("<center>").count(), 1, "{output}");
}

#[test]
fn menu_with_another_align_is_not_centered() {
    let output = Inky::new().transform(r##"<menu align="left"><item href="#a">A</item></menu>"##);
    assert!(!output.contains("float-center"), "{output}");
    assert!(!output.contains("<center>"), "{output}");
}
