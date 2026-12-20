// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex03::{c_to_f, f_to_c};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn freezing_and_boiling() {
    assert!(close(f_to_c(32.0), 0.0));
    assert!(close(f_to_c(212.0), 100.0));
    assert!(close(c_to_f(100.0), 212.0));
}

#[test]
fn minus_forty_is_the_same() {
    assert!(close(f_to_c(-40.0), -40.0));
    assert!(close(c_to_f(-40.0), -40.0));
}

#[test]
fn round_trip() {
    assert!(close(c_to_f(f_to_c(98.6)), 98.6));
}
