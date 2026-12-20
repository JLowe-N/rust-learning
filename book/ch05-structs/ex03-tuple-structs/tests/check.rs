// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex03::{to_feet, total, Meters};

#[test]
fn converts() {
    let f = to_feet(Meters(10.0));
    assert!((f.0 - 32.8084).abs() < 1e-9);
}

#[test]
fn adds() {
    assert_eq!(total(Meters(1.5), Meters(2.0)), Meters(3.5));
}
