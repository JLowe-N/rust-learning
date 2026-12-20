// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex04::build;

#[test]
fn builds_in_order() {
    assert_eq!(build(), "start, one, two");
}

#[test]
fn no_clone() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(!src.contains("clone"), "fix it by reordering, not cloning");
}
