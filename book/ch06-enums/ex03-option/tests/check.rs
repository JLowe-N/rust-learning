// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex03::{divide, or_zero, plus_one};

#[test]
fn plus_one_works() {
    assert_eq!(plus_one(Some(5)), Some(6));
    assert_eq!(plus_one(None), None);
}

#[test]
fn divide_works() {
    assert_eq!(divide(10, 3), Some(3));
    assert_eq!(divide(1, 0), None);
}

#[test]
fn or_zero_works() {
    assert_eq!(or_zero(Some(-7)), -7);
    assert_eq!(or_zero(None), 0);
    assert_eq!(or_zero(divide(4, 0)), 0);
}
