// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex07::{middle, sum};

#[test]
fn sums() {
    assert_eq!(sum(&[1, 2, 3]), 6);
    assert_eq!(sum(&[]), 0);
    let v = vec![10, -10, 5];
    assert_eq!(sum(&v[1..]), -5);
}

#[test]
fn middles() {
    assert_eq!(middle(&[1, 2, 3, 4]), &[2, 3]);
    assert_eq!(middle(&[1, 2, 3]), &[2]);
    assert_eq!(middle(&[1, 2]), &[] as &[i32]);
}
