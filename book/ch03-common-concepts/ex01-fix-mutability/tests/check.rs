// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex01::countdown_total;

#[test]
fn sums_down() {
    assert_eq!(countdown_total(4), 10);
    assert_eq!(countdown_total(1), 1);
    assert_eq!(countdown_total(0), 0);
}
