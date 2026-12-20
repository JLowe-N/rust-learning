// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex02::spaces;

#[test]
fn counts() {
    assert_eq!(spaces("   "), 3);
    assert_eq!(spaces(""), 0);
}

#[test]
fn shadows() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(src.matches("let spaces").count() >= 2, "shadow `spaces` with a second `let spaces = ...`");
}
