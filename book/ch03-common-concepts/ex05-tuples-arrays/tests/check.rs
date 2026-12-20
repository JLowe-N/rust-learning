// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex05::{min_max, swap};

#[test]
fn finds_min_and_max() {
    assert_eq!(min_max([3, -1, 7, 0, 7]), (-1, 7));
    assert_eq!(min_max([5, 5, 5, 5, 5]), (5, 5));
    assert_eq!(min_max([-9, -8, -7, -6, -5]), (-9, -5));
}

#[test]
fn swaps() {
    assert_eq!(swap((1, 'a')), ('a', 1));
}
