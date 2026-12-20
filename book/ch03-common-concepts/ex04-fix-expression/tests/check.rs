// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex04::{plus_one, square};

#[test]
fn works() {
    assert_eq!(plus_one(41), 42);
    assert_eq!(square(-3), 9);
}

#[test]
fn no_return_keyword() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(!src.contains("return"), "fix it by making the last line an expression, not with `return`");
}
