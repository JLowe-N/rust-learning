// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use std::cmp::Ordering;
use ch02_ex01::compare;

#[test]
fn too_small() {
    assert_eq!(compare(10, 42), Ordering::Less);
}

#[test]
fn too_big() {
    assert_eq!(compare(99, 42), Ordering::Greater);
}

#[test]
fn exact() {
    assert_eq!(compare(42, 42), Ordering::Equal);
}
