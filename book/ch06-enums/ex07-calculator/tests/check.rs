// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex07::{apply, run, Op};

#[test]
fn basic_ops() {
    assert_eq!(apply(Op::Add, 2, 3), Some(5));
    assert_eq!(apply(Op::Sub, 2, 3), Some(-1));
    assert_eq!(apply(Op::Mul, -4, 3), Some(-12));
    assert_eq!(apply(Op::Div, 7, 2), Some(3));
}

#[test]
fn failures() {
    assert_eq!(apply(Op::Div, 1, 0), None);
    assert_eq!(apply(Op::Add, i64::MAX, 1), None);
    assert_eq!(apply(Op::Mul, i64::MIN, -1), None);
}

#[test]
fn runs_steps() {
    assert_eq!(run(1, &[(Op::Add, 4), (Op::Mul, 10), (Op::Div, 5)]), Some(10));
    assert_eq!(run(1, &[]), Some(1));
}

#[test]
fn stops_on_failure() {
    assert_eq!(run(1, &[(Op::Div, 0), (Op::Add, 1)]), None);
}
