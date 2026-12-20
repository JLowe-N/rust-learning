// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex06::{cycle_time, Light};

#[test]
fn order() {
    assert_eq!(Light::Green.next(), Light::Yellow);
    assert_eq!(Light::Yellow.next(), Light::Red);
    assert_eq!(Light::Red.next(), Light::Green);
}

#[test]
fn timings() {
    assert_eq!(Light::Red.seconds(), 30);
    assert_eq!(cycle_time(), 60);
}
