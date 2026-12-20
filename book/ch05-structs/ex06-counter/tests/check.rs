// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex06::Counter;

#[test]
fn counts_to_the_limit() {
    let mut c = Counter::new(2);
    assert!(c.click());
    assert!(c.click());
    assert!(!c.click());
    assert_eq!(c.count(), 2);
}

#[test]
fn resets() {
    let mut c = Counter::new(5);
    c.click();
    c.reset();
    assert_eq!(c.count(), 0);
    assert!(c.click());
}

#[test]
fn zero_limit() {
    let mut c = Counter::new(0);
    assert!(!c.click());
}
