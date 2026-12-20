// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex04::{turn_right, Direction};

#[test]
fn full_circle() {
    let mut d = Direction::North;
    for _ in 0..4 {
        d = turn_right(d);
    }
    assert_eq!(d, Direction::North);
    assert_eq!(turn_right(Direction::West), Direction::North);
}

#[test]
fn no_catch_all() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(!src.contains("_ =>"), "name the missing variant instead of using `_`");
}
