// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex02::{dark_mode, Settings};

#[test]
fn only_theme_changes() {
    let base = Settings {
        theme: String::from("light"),
        font_size: 14,
        show_line_numbers: true,
        tab_width: 4,
    };
    let want = Settings { theme: String::from("dark"), font_size: 14, show_line_numbers: true, tab_width: 4 };
    assert_eq!(dark_mode(base), want);
}

#[test]
fn uses_update_syntax() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(src.contains("..base"), "use `..base`");
}
