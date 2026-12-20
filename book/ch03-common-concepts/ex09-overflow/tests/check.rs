// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex09::add_capped;

#[test]
fn normal_sums() {
    assert_eq!(add_capped(2, 3), 5);
    assert_eq!(add_capped(200, 55), 255);
}

#[test]
fn caps_at_255() {
    assert_eq!(add_capped(250, 10), 255);
    assert_eq!(add_capped(255, 255), 255);
}

#[test]
fn does_it_by_hand() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(!src.contains("saturating_add") && !src.contains("checked_add"), "do it without the built-ins");
}
